#!/usr/bin/env bats
# Linting: shellcheck tests/unit/stack_up.bats
# Testing: bats tests/unit/stack_up.bats
# Frameworks: bats, git
#
# M6/TASK-7 (Devil-Auflage): Ein bestehendes Named Volume calc_pgdata
# durchlaeuft den Init-Hook nie. Fehlen dann pg_otel oder die Monitor-Rolle,
# darf stack-up.sh nicht still weiterlaufen, sondern muss fail-fast mit einer
# deutschen FEHLER-Meldung auf scripts/stack-down.sh --volumes verweisen.
#
# Verhaltenstest ohne echte Container: podman-compose, podman, curl und psql
# sind Stubs ueber PATH. Die Stubs melden Erfolg, liefern aber keine
# Datenbankzeilen -- genau der Zustand "Extension/Rolle fehlt in der DB".
# Ein Stub, der stattdessen einen Fehler-Exit liefert, waere zu schwach: echtes
# psql endet bei einer leeren Treffermenge ebenfalls mit 0.

setup() {
  load compose_helpers
  setup_compose_paths
  TMPBASE="$ROOT/tmp"
  mkdir -p "$TMPBASE"
  FAKE="$(mktemp -d "$TMPBASE/stack-up.XXXXXX")"
  STUB_BIN="$FAKE/bin"
  mkdir -p "$STUB_BIN" "$FAKE/scripts" "$FAKE/config" "$FAKE/services/otel"

  # Eigene Git-Wurzel, damit stack-up.sh seine Pfade in der Kopie aufloest.
  git init -q "$FAKE"
  cp "$ROOT/scripts/stack-up.sh" "$FAKE/scripts/stack-up.sh"

  cat >"$STUB_BIN/podman-compose" <<'SH'
#!/usr/bin/env bash
exit 0
SH
  cat >"$STUB_BIN/podman" <<'SH'
#!/usr/bin/env bash
exit 0
SH
  cat >"$STUB_BIN/curl" <<'SH'
#!/usr/bin/env bash
exit 0
SH
  cat >"$STUB_BIN/psql" <<'SH'
#!/usr/bin/env bash
exit 0
SH
  chmod +x "$STUB_BIN"/*

  printf 'services: {}\n' >"$FAKE/podman-compose.yml"
  # Kein Debug-Exporter: stack-up.sh setzt keine Pasta-Option.
  printf 'receivers:\n  otlp:\n' >"$FAKE/services/otel/otel-collector-config.yaml"
  cat >"$FAKE/config/local-secrets.conf" <<'CONF'
LOOPBACK_BIND=127.0.0.1
WEBUI_PORT=8080
POSTGRES_USER=calculator
POSTGRES_PASSWORD=dummy
POSTGRES_DB=calculator
OTEL_MONITOR_USER=otel_monitor
OTEL_MONITOR_PASSWORD=dummy
REDIS_PASSWORD=dummy
CONF
}

teardown() {
  rm -rf "$FAKE"
}

@test "M6-T7: stack-up.sh bricht ab, wenn pg_otel oder die Monitor-Rolle in der DB fehlen" {
  run env PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/stack-up.sh" --timeout 1
  # Ohne DB-Pruefung meldet das Skript "Stack ist bereit" und endet mit 0.
  [ "$status" -ne 0 ] \
    || { fail "stack-up.sh lief trotz fehlender pg_otel-Extension/Monitor-Rolle erfolgreich durch"; return 1; }
  grep -qE 'FEHLER' <<<"$output" \
    || { fail "stack-up.sh meldet keinen FEHLER: $output"; return 1; }
  grep -qF 'scripts/stack-down.sh --volumes' <<<"$output" \
    || { fail "FEHLER-Meldung weist nicht auf scripts/stack-down.sh --volumes hin: $output"; return 1; }
  ! grep -qF 'Stack ist bereit' <<<"$output" \
    || { fail "stack-up.sh meldet den Stack trotz fehlender DB-Objekte als bereit"; return 1; }
}
