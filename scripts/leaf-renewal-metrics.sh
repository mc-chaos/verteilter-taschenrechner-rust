#!/bin/sh
# Linting: shellcheck scripts/leaf-renewal-metrics.sh
# Testing: podman-compose exec webui /usr/local/bin/leaf-renewal-metrics.sh --once
# Frameworks: step (smallstep CLI), busybox (sh, date, pgrep, nc)
#
# Exportiert den Zustand des nginx-Leaf-Zertifikats als StatsD-Gauges an den
# Collector (services/otel/otel-collector-config.yaml, Receiver `statsd`).
# Der Loop laeuft im webui-Container, gestartet vom command-Wrapper in
# podman-compose.yml: Dort liegen Cert-Volume, step-CLI und der Renewal-Daemon.
#
# Metriken und Alarmgrenzen:
#   webui.leaf.expiry_seconds     Restlaufzeit des Leafs in Sekunden (>= 0).
#                                Alarm: Wert faellt gegen 0.
#   webui.leaf.renewal_overdue    1, wenn weniger als ein Sechstel der Laufzeit
#                                uebrig ist. `step ca renew` erneuert bei 2/3
#                                verbrauchter Laufzeit; der Puffer bis 1/6 ist
#                                die Alarmgrenze (ueberfaelliges Renewal).
#   webui.leaf.renewal_daemon_up  0, wenn kein `step ca renew`-Prozess laeuft.
#                                Ein toter Daemon erneuert nie wieder.
#
# Kein stiller Fallback: Ist das Zertifikat nicht lesbar oder nicht parsebar,
# schreibt das Skript eine deutsche Warnung auf stderr und sendet in dieser
# Runde keine Ablaufmetrik. Die Verfuegbarkeit der WebUI haengt nicht am Loop;
# ein Fehler bleibt im Container-Log und als fehlende Metrik sichtbar.
#
# Kein `pipefail`: Das Skript laeuft sowohl im Alpine-Container (busybox ash)
# als auch in den bats-Tests unter ubuntu-24.04, wo /bin/sh = dash ist und
# `-o pipefail` ablehnt ("Illegal option -o pipefail"). Die Stellen, an denen
# pipefail sonst griffe (Pipelines in $() sowie step/date-Aufrufe), sind durch
# explizite Pruefungen (if !, || und case auf leere/nicht-numerische Werte)
# abgesichert. `-eu` bleibt erhalten.
set -eu

TLS_CERT="${TLS_CERT:-/etc/nginx/tls/tls.crt}"
STATSD_HOST="${STATSD_HOST:-otel-collector}"
STATSD_PORT="${STATSD_PORT:-8125}"
INTERVAL="${INTERVAL:-60}"

warn() { printf 'WARNUNG: %s\n' "$*" >&2; }

send() {
    if ! printf '%s\n' "$1" | nc -u -w1 "${STATSD_HOST}" "${STATSD_PORT}" >/dev/null 2>&1; then
        warn "StatsD-Metrik nicht gesendet: $1"
    fi
}

# Liest notAfter und Gesamtlaufzeit aus dem JSON von `step certificate inspect`
# und sendet die Gauges. Das JSON ist eingerueckt; `tr -d '\n '` macht daraus
# eine Zeile, damit die sed-Ausdruecke das validity-Objekt mit einem Griff
# treffen (ein `"length"` gibt es auch unter subject_key_info).
collect() {
    if pgrep -x step >/dev/null 2>&1; then
        send 'webui.leaf.renewal_daemon_up:1|g'
    else
        send 'webui.leaf.renewal_daemon_up:0|g'
    fi

    if [ ! -s "${TLS_CERT}" ]; then
        warn "Leaf-Zertifikat ${TLS_CERT} fehlt oder ist leer; keine Ablaufmetrik."
        return 0
    fi
    if ! json="$(step certificate inspect --format json "${TLS_CERT}")"; then
        warn "step certificate inspect scheiterte fuer ${TLS_CERT}; keine Ablaufmetrik."
        return 0
    fi

    flat="$(printf '%s' "${json}" | tr -d '\n ')"
    not_after="$(printf '%s' "${flat}" | sed -n 's/.*"validity":{[^}]*"end":"\([^"]*\)".*/\1/p')"
    lifetime="$(printf '%s' "${flat}" | sed -n 's/.*"validity":{[^}]*"length":\([0-9][0-9]*\).*/\1/p')"
    if [ -z "${not_after}" ] || [ -z "${lifetime}" ] || [ "${lifetime}" -le 0 ]; then
        warn "notAfter oder Laufzeit nicht aus ${TLS_CERT} lesbar; keine Ablaufmetrik."
        return 0
    fi

    # busybox date versteht "YYYY-MM-DD HH:MM:SS"; das abschliessende Z wird
    # entfernt und -u macht die Zeitzone explizit.
    end_epoch="$(date -u -d "$(printf '%s' "${not_after}" | sed 's/T/ /; s/Z$//')" +%s 2>/dev/null)" || {
        warn "notAfter ${not_after} ist kein gueltiges Datum; keine Ablaufmetrik."
        return 0
    }
    case "${end_epoch}" in
        '' | *[!0-9]*)
            warn "notAfter ${not_after} ergab keinen Zeitstempel; keine Ablaufmetrik."
            return 0
            ;;
    esac

    remaining=$((end_epoch - $(date +%s)))
    [ "${remaining}" -ge 0 ] || remaining=0
    send "webui.leaf.expiry_seconds:${remaining}|g"
    if [ "$((remaining * 6))" -lt "${lifetime}" ]; then
        send 'webui.leaf.renewal_overdue:1|g'
    else
        send 'webui.leaf.renewal_overdue:0|g'
    fi
}

if [ "${1:-}" = "--once" ]; then
    collect
    exit 0
fi

while :; do
    collect
    sleep "${INTERVAL}"
done
