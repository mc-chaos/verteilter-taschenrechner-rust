#!/usr/bin/env bats
# Linting: shellcheck tests/unit/stack_up.bats
# Testing: bats tests/unit/stack_up.bats
# Frameworks: bats, git
#
# M6/TASK-7 (Devil-Auflage): Ein bestehendes Named Volume calc_pgdata
# durchlaeuft den Init-Hook nie. Fehlen dann pg_otel oder die Monitor-Rolle,
# darf stack-up.sh nicht still weiterlaufen, sondern muss fail-fast mit einer
# deutschen FEHLER-Meldung auf scripts/stack-down.sh --volumes verweisen.
# Die Rolle allein genuegt nicht: auch der Login der Monitor-Rolle mit
# OTEL_MONITOR_PASSWORD muss geprueft werden, sonst bleibt eine Rolle mit
# falschem Passwort stumm kaputt.
#
# Verhaltenstest ohne echte Container: podman-compose, podman, curl und psql
# sind Stubs ueber PATH. Die Stubs unterscheiden zwischen der Zustandsabfrage
# (pg_otel/Rolle) und dem Login der Monitor-Rolle:
#   DB_STATE         Zeilen der Zustandsabfrage (Standard: leer = fehlt)
#   MONITOR_LOGIN_OK 1 = Login gelingt, 0 = Login schlaegt fehl (Standard)
#   LOGIN_MARKER     Datei, die bei jedem Login-Versuch angelegt wird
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

  # Gemeinsames Verhalten jedes DB-exec-Aufrufs; Argumente sind die
  # psql-Argumente. Der Login der Monitor-Rolle ist daran erkennbar, dass
  # otel_monitor als eigener Wert oder als Ziel von -U/--username auftaucht.
  # Steckt er in einem -c-Skript, unterscheidet die Zustandsabfrage
  # (pg_roles/pg_extension) den Login vom Zustandscheck.
  cat >"$STUB_BIN/db_exec_stub" <<'SH'
#!/usr/bin/env bash
login=0
for arg in "$@"; do
  case "$arg" in
    otel_monitor | --username=otel_monitor | -Uotel_monitor) login=1 ;;
    *)
      if [[ "$arg" == *otel_monitor* && "$arg" != *pg_roles* && "$arg" != *pg_extension* ]]; then
        login=1
      fi
      ;;
  esac
done
if [ "$login" = 1 ]; then
  : >"${LOGIN_MARKER:-/dev/null}"
  if [ "${MONITOR_LOGIN_OK:-0}" = 1 ]; then
    exit 0
  fi
  printf 'psql: FEHLER: Passwort-Authentifizierung fuer Benutzer otel_monitor fehlgeschlagen\n' >&2
  exit 2
fi
printf '%s\n' "${DB_STATE:-}"
exit 0
SH
  chmod +x "$STUB_BIN/db_exec_stub"

  # podman-compose und podman: `exec ... psql ...` geht an den DB-Stub,
  # alles andere (config, up, ps) ist erfolgreich.
  local tool
  for tool in podman-compose podman; do
    cat >"$STUB_BIN/$tool" <<'SH'
#!/usr/bin/env bash
in_exec=0
args=("$@")
for i in "${!args[@]}"; do
  if [ "${args[$i]}" = exec ]; then
    in_exec=1
    continue
  fi
  if [ "$in_exec" = 1 ] && [ "${args[$i]}" = psql ]; then
    exec "$(dirname "$0")/db_exec_stub" "${args[@]:$((i + 1))}"
  fi
done
exit 0
SH
    chmod +x "$STUB_BIN/$tool"
  done

  cat >"$STUB_BIN/curl" <<'SH'
#!/usr/bin/env bash
exit 0
SH
  chmod +x "$STUB_BIN/curl"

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

@test "M6-T7: stack-up.sh meldet Erfolg, wenn pg_otel, Monitor-Rolle und Login vorhanden sind" {
  run env PATH="$STUB_BIN:$PATH" DB_STATE='1|1' MONITOR_LOGIN_OK=1 \
    LOGIN_MARKER="$FAKE/login" bash "$FAKE/scripts/stack-up.sh" --timeout 1
  [ "$status" -eq 0 ] \
    || { fail "stack-up.sh endete mit $status statt 0: $output"; return 1; }
  grep -qF 'Stack ist bereit' <<<"$output" \
    || { fail "stack-up.sh meldet den Stack nicht als bereit: $output"; return 1; }
  # Positivkontrolle: der Login-Pfad muss wirklich beschritten worden sein,
  # sonst waere der folgende Fehlerfall nicht vom Login abhaengig.
  [ -f "$FAKE/login" ] \
    || { fail "stack-up.sh prueft den Login der Monitor-Rolle nicht"; return 1; }
}

@test "M6-T7: stack-up.sh bricht ab, wenn der Login der Monitor-Rolle fehlschlaegt" {
  run env PATH="$STUB_BIN:$PATH" DB_STATE='1|1' MONITOR_LOGIN_OK=0 \
    bash "$FAKE/scripts/stack-up.sh" --timeout 1
  [ "$status" -ne 0 ] \
    || { fail "stack-up.sh lief trotz fehlgeschlagenem Login der Monitor-Rolle erfolgreich durch"; return 1; }
  grep -qE 'FEHLER' <<<"$output" \
    || { fail "stack-up.sh meldet keinen FEHLER: $output"; return 1; }
  grep -qF 'scripts/stack-down.sh --volumes' <<<"$output" \
    || { fail "FEHLER-Meldung weist nicht auf scripts/stack-down.sh --volumes hin: $output"; return 1; }
  ! grep -qF 'Stack ist bereit' <<<"$output" \
    || { fail "stack-up.sh meldet den Stack trotz fehlgeschlagenem Monitor-Login als bereit"; return 1; }
}
