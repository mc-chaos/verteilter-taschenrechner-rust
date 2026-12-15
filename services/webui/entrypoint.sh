#!/bin/sh
# Linting: shellcheck services/webui/entrypoint.sh
# Testing: shellcheck; nginx -t (services/webui/nginx.conf)
# Frameworks: nginx, step (smallstep CLI)
#
# Startet nginx und daneben den Renewal-Daemon der step-ca. Die Werte kommen
# ausschliesslich zur Laufzeit aus der Umgebung (podman-compose.yml zieht sie
# aus config/local-secrets.conf); im Repository stehen keine Secrets.
# Alpine /bin/sh ist busybox ash und unterstuetzt pipefail; shellcheck bewertet
# POSIX sh strenger als die tatsaechliche Shell.
# shellcheck disable=SC3040
set -euo pipefail

TLS_DIR="${TLS_DIR:-/etc/nginx/tls}"
TLS_CERT="${TLS_CERT:-${TLS_DIR}/tls.crt}"
TLS_KEY="${TLS_KEY:-${TLS_DIR}/tls.key}"
TLS_CA="${TLS_CA:-${TLS_DIR}/ca.crt}"

: "${STEP_CA_URL:?STEP_CA_URL fehlt}"
: "${STEP_CA_PROVISIONER:?STEP_CA_PROVISIONER fehlt}"
: "${STEP_CA_PROVISIONER_PASSWORD:?STEP_CA_PROVISIONER_PASSWORD fehlt}"

if [ ! -r "${TLS_CA}" ]; then
    printf 'FEHLER: CA-Root %s fehlt. Sie muss aus der step-ca ins nginx_certs-Volume gelegt werden.\n' \
        "${TLS_CA}" >&2
    exit 1
fi

if [ ! -w "${TLS_DIR}" ]; then
    printf 'FEHLER: %s ist nicht beschreibbar; step kann das Leaf-Zertifikat nicht erneuern.\n' \
        "${TLS_DIR}" >&2
    exit 1
fi

# Der Provisioner-Schluessel wird nur zur Laufzeit entschluesselt. Die Datei
# liegt im tmpfs /tmp und bleibt fuer die Lebensdauer des Renewal-Daemons
# bestehen (er liest sie bei jeder Erneuerung erneut).
password_file="$(mktemp /tmp/step-provisioner.XXXXXX)"
chmod 600 "${password_file}"
printf '%s' "${STEP_CA_PROVISIONER_PASSWORD}" >"${password_file}"

# Erstes Leaf-Zertifikat ausstellen, falls das Volume noch leer ist. step-ca
# kann beim Start noch nicht bereit sein; deshalb mit begrenzten Versuchen.
if [ ! -s "${TLS_CERT}" ] || [ ! -s "${TLS_KEY}" ]; then
    attempt=1
    while :; do
        if step ca certificate webui "${TLS_CERT}" "${TLS_KEY}" \
            --san localhost --san webui \
            --ca-url "${STEP_CA_URL}" --root "${TLS_CA}" \
            --provisioner "${STEP_CA_PROVISIONER}" \
            --provisioner-password-file "${password_file}" \
            --password-file "${password_file}"; then
            break
        fi
        if [ "${attempt}" -ge 30 ]; then
            printf 'FEHLER: Leaf-Zertifikat konnte nach %s Versuchen nicht ausgestellt werden.\n' \
                "${attempt}" >&2
            exit 1
        fi
        printf 'step-ca noch nicht bereit (Versuch %s/30), warte 2 s ...\n' "${attempt}" >&2
        attempt=$((attempt + 1))
        sleep 2
    done
fi

# Erneuerung vor Ablauf (Standard: nach 2/3 der Laufzeit); danach laedt nginx
# die neuen Zertifikatsdateien. mTLS nutzt das vorhandene Leaf-Zertifikat.
step ca renew --daemon --exec "nginx -s reload" \
    --ca-url "${STEP_CA_URL}" --root "${TLS_CA}" \
    --password-file "${password_file}" \
    "${TLS_CERT}" "${TLS_KEY}" &

exec "$@"
