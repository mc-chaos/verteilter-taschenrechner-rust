#!/usr/bin/env bats
# Linting: shellcheck tests/unit/leaf_renewal_metrics.bats
# Testing: bats tests/unit/leaf_renewal_metrics.bats
# Frameworks: bats, sh
#
# TASK-62: Regressionstests fuer scripts/leaf-renewal-metrics.sh (committet in
# 0ed3248). Geprueft wird das Verhalten an der Schnittstelle: die drei
# StatsD-Gauges webui.leaf.expiry_seconds, webui.leaf.renewal_overdue und
# webui.leaf.renewal_daemon_up werden gesendet, renewal_overdue ist bei
# abgelaufenem Zertifikat 1 und bei fehlendem/unlesbarem Zertifikat wird keine
# Ablaufmetrik gesendet.
#
# Es laeuft kein echter Collector und kein step-ca: step, date, nc und pgrep
# sind Shims im PATH. nc schreibt jede Metrik in eine Datei, date liefert feste
# Zeitstempel aus der Umgebung. Ein unerwarteter Aufruf eines Shims scheitert
# laut, statt still einen Ersatzwert zu liefern.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  SCRIPT="$ROOT/scripts/leaf-renewal-metrics.sh"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-leaf-XXXXXX")"
  SHIMS="$FIXTURE/shims"
  mkdir -p "$SHIMS"
  CERT="$FIXTURE/tls.crt"
  NC_LOG="$FIXTURE/statsd.log"
  : > "$NC_LOG"

  # Feste Zeitbasis: notAfter ist 1000 s nach "jetzt", Laufzeit 6000 s.
  DATE_NOW=1000000
  DATE_END=1001000
  LIFETIME=6000
  PGREP_STEP_RUNNING=1
  STEP_FAIL=0
  STEP_JSON="$(printf '{\n  "validity": {\n    "end": "2030-01-01T00:00:00Z",\n    "length": %s\n  }\n}' "$LIFETIME")"

  write_shim date <<'SHIM'
#!/bin/sh
# Nur die beiden Aufrufe des Skripts: "date -u -d <datum> +%s" und "date +%s".
if [ "${1:-}" = "+%s" ]; then
  printf '%s\n' "${DATE_NOW:?DATE_NOW fehlt}"
  exit 0
fi
if [ "${1:-}" = "-u" ] && [ "${2:-}" = "-d" ]; then
  printf '%s\n' "${DATE_END:?DATE_END fehlt}"
  exit 0
fi
echo "date-Shim: unerwartete Argumente: $*" >&2
exit 2
SHIM

  write_shim step <<'SHIM'
#!/bin/sh
[ "${1:-}" = certificate ] && [ "${2:-}" = inspect ] \
  || { echo "step-Shim: unerwartete Argumente: $*" >&2; exit 2; }
[ "${STEP_FAIL:-0}" = 1 ] && exit 1
[ -n "${STEP_JSON:-}" ] || { echo "step-Shim: STEP_JSON fehlt" >&2; exit 1; }
printf '%s\n' "$STEP_JSON"
SHIM

  write_shim nc <<'SHIM'
#!/bin/sh
# Sammelt die gesendeten Metriken zeilenweise; kein Netzwerk.
cat >> "${NC_LOG:?NC_LOG fehlt}"
SHIM

  write_shim pgrep <<'SHIM'
#!/bin/sh
[ "${PGREP_STEP_RUNNING:-0}" = 1 ]
SHIM
}

teardown() {
  rm -rf "$FIXTURE"
}

write_shim() {
  local name="$1"
  cat > "$SHIMS/$name"
  chmod +x "$SHIMS/$name"
}

run_once() {
  run env \
    PATH="$SHIMS:$PATH" \
    TLS_CERT="$CERT" \
    STATSD_HOST="statsd.test" \
    STATSD_PORT="8125" \
    DATE_NOW="$DATE_NOW" \
    DATE_END="$DATE_END" \
    STEP_JSON="$STEP_JSON" \
    STEP_FAIL="$STEP_FAIL" \
    PGREP_STEP_RUNNING="$PGREP_STEP_RUNNING" \
    NC_LOG="$NC_LOG" \
    "$SCRIPT" --once
}

assert_exit_ok() {
  [ "$status" -eq 0 ] || { echo "Exit $status, Ausgabe: $output" >&3; return 1; }
}

assert_metric() {
  local line="$1:${2}|g"
  grep -qxF -- "$line" "$NC_LOG" \
    || { echo "FEHLGESCHLAGEN: Metrik '$line' fehlt. Gesendet:" >&3; cat "$NC_LOG" >&3; return 1; }
}

assert_no_metric() {
  local name="$1"
  ! grep -q "^${name}:" "$NC_LOG" \
    || { echo "FEHLGESCHLAGEN: Metrik '$name' darf nicht gesendet werden. Gesendet:" >&3; cat "$NC_LOG" >&3; return 1; }
}

@test "TASK-62: Skript ist syntaktisch gueltig (bash -n)" {
  run bash -n "$SCRIPT"
  assert_exit_ok
}

@test "TASK-62: sendet expiry_seconds, renewal_overdue und renewal_daemon_up" {
  printf 'dummy-zertifikat\n' > "$CERT"
  run_once
  assert_exit_ok
  assert_metric webui.leaf.renewal_daemon_up 1
  assert_metric webui.leaf.expiry_seconds 1000
  assert_metric webui.leaf.renewal_overdue 0
}

@test "TASK-62: abgelaufenes Zertifikat setzt renewal_overdue auf 1" {
  printf 'dummy-zertifikat\n' > "$CERT"
  DATE_END=1000500
  run_once
  assert_exit_ok
  assert_metric webui.leaf.expiry_seconds 500
  assert_metric webui.leaf.renewal_overdue 1
}

@test "TASK-62: knapp unter einem Sechstel Restlaufzeit ist ueberfaellig" {
  printf 'dummy-zertifikat\n' > "$CERT"
  DATE_END=1000999
  run_once
  assert_exit_ok
  assert_metric webui.leaf.expiry_seconds 999
  assert_metric webui.leaf.renewal_overdue 1
}

@test "TASK-62: toter Renewal-Daemon setzt renewal_daemon_up auf 0" {
  printf 'dummy-zertifikat\n' > "$CERT"
  PGREP_STEP_RUNNING=0
  run_once
  assert_exit_ok
  assert_metric webui.leaf.renewal_daemon_up 0
  assert_metric webui.leaf.expiry_seconds 1000
}

@test "TASK-62: fehlendes Zertifikat warnt und sendet keine Ablaufmetrik" {
  run_once
  assert_exit_ok
  [[ "$output" == *"WARNUNG: Leaf-Zertifikat"* ]] \
    || { echo "Warnung fehlt: $output" >&3; return 1; }
  assert_metric webui.leaf.renewal_daemon_up 1
  assert_no_metric webui.leaf.expiry_seconds
  assert_no_metric webui.leaf.renewal_overdue
}

@test "TASK-62: gescheiterte Zertifikatspruefung sendet keine Ablaufmetrik" {
  printf 'dummy-zertifikat\n' > "$CERT"
  STEP_FAIL=1
  run_once
  assert_exit_ok
  [[ "$output" == *"step certificate inspect scheiterte"* ]] \
    || { echo "Warnung fehlt: $output" >&3; return 1; }
  assert_no_metric webui.leaf.expiry_seconds
  assert_no_metric webui.leaf.renewal_overdue
}

@test "TASK-62: unlesbare Laufzeitangaben senden keine Ablaufmetrik" {
  printf 'dummy-zertifikat\n' > "$CERT"
  STEP_JSON='{"validity": {}}'
  run_once
  assert_exit_ok
  [[ "$output" == *"notAfter oder Laufzeit"* ]] \
    || { echo "Warnung fehlt: $output" >&3; return 1; }
  assert_no_metric webui.leaf.expiry_seconds
  assert_no_metric webui.leaf.renewal_overdue
}
