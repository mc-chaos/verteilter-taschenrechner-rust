#!/usr/bin/env bats
# Linting: shellcheck tests/unit/stack_up.bats
# Testing: bats tests/unit/stack_up.bats
# Frameworks: bats, git
#
# M6/TASK-7 (Devil-Auflage): Ein bestehendes Named Volume calc_pgdata
# durchlaeuft den Init-Hook nie. Fehlen dann pg_otel, die Monitor-Rolle oder
# ihre pg_monitor-Mitgliedschaft, darf stack-up.sh nicht still weiterlaufen,
# sondern muss fail-fast mit einer deutschen FEHLER-Meldung auf
# scripts/stack-down.sh --volumes verweisen.
# Die Rolle allein genuegt nicht: auch der Login der Monitor-Rolle mit
# OTEL_MONITOR_PASSWORD muss geprueft werden, sonst bleibt eine Rolle mit
# falschem Passwort stumm kaputt.
#
# Verhaltenstest ohne echte Container: podman-compose, podman, curl und psql
# sind Stubs ueber PATH. Die Stubs unterscheiden zwischen der Zustandsabfrage
# (pg_otel/Rolle/pg_monitor-Mitgliedschaft) und dem Login der Monitor-Rolle.
# Der Login-Stub entscheidet wie eine echte Datenbank anhand von PGPASSWORD,
# nicht anhand der Argumente:
#   DB_STATE              Felder der Zustandsabfrage
#                         pg_otel|Rolle|pg_monitor-Mitgliedschaft
#                         (Standard: leer = fehlt)
#   MONITOR_ROLE_PASSWORD in der DB gespeichertes Passwort der Rolle
#                         (Standard: dummy)
#   LOGIN_MARKER          Datei, die bei jedem Login-Versuch angelegt wird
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

  # Gemeinsames Verhalten jedes DB-exec-Aufrufs. Ist PGPASSWORD gesetzt, ist
  # es ein Login-Versuch: Erfolg nur, wenn das Passwort zum in der DB
  # gespeicherten Passwort der Monitor-Rolle passt (MONITOR_ROLE_PASSWORD).
  # Ohne PGPASSWORD ist es die Zustandsabfrage und liefert DB_STATE.
  cat >"$STUB_BIN/db_exec_stub" <<'SH'
#!/usr/bin/env bash
if [ -n "${PGPASSWORD:-}" ]; then
  : >"${LOGIN_MARKER:-/dev/null}"
  if [ "${PGPASSWORD}" = "${MONITOR_ROLE_PASSWORD:-dummy}" ]; then
    exit 0
  fi
  printf 'psql: FEHLER: Passwort-Authentifizierung fuer Benutzer otel_monitor fehlgeschlagen\n' >&2
  exit 2
fi
printf '%s\n' "${DB_STATE:-}"
exit 0
SH
  chmod +x "$STUB_BIN/db_exec_stub"

  # podman-compose und podman: jedes `exec` geht an den DB-Stub,
  # alles andere (config, up, ps) ist erfolgreich.
  local tool
  for tool in podman-compose podman; do
    cat >"$STUB_BIN/$tool" <<'SH'
#!/usr/bin/env bash
for arg in "$@"; do
  if [ "$arg" = exec ]; then
    exec "$(dirname "$0")/db_exec_stub"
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
  # Vollstaendige Pflichtvariablen aus config/env-template: sonst bricht
  # stack-up.sh schon an einer fehlenden Variable ab und der Test prueft
  # nicht mehr seine eigentliche Aussage (DB-Zustand, Login, Mitgliedschaft).
  cat >"$FAKE/config/local-secrets.conf" <<'CONF'
LOOPBACK_BIND=127.0.0.1
WEBUI_PORT=8443
POSTGRES_USER=calculator
POSTGRES_PASSWORD=dummy
POSTGRES_DB=calculator
OTEL_MONITOR_USER=otel_monitor
OTEL_MONITOR_PASSWORD=dummy
REDIS_PASSWORD=dummy
OIDC_ISSUER=https://localhost:8443/auth/v1/
RAUTHY_PUB_URL=https://localhost:8443/auth/v1/
RAUTHY_INTERNAL_URL=https://rauthy:8443
ENC_KEYS=testkey01/YWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWE=
ENC_KEY_ACTIVE=testkey01
HQL_SECRET_RAFT=dummy
HQL_SECRET_API=dummy
HQL_NODE_ID=1
RP_ID=localhost
RP_ORIGIN=https://localhost:8443
OIDC_AUDIENCE_FRONTEND=frontend
OIDC_AUDIENCE_BACKEND=backend
OIDC_AUDIENCE_COLLECTOR=otlp-collector
OIDC_CLIENT_ID_BFF=bff
OIDC_CLIENT_SECRET_BFF=dummy
OIDC_CLIENT_ID_BACKEND=backend
OIDC_CLIENT_SECRET_BACKEND=dummy
OIDC_CLIENT_ID_OPERATOR=operator
OIDC_CLIENT_SECRET_OPERATOR=dummy
OIDC_COLLECTOR_CLIENT_ID=collector
OIDC_COLLECTOR_CLIENT_SECRET=dummy
SESSION_SECRET=dummy
STEP_CA_NAME=Rechner-Dev-CA
STEP_CA_URL=https://step-ca:9000
STEP_CA_PROVISIONER=rechner-jwk
STEP_CA_PROVISIONER_PASSWORD=dummy
STEP_CA_PASSWORD=dummy
DB_MIGRATOR_USER=migrator
DB_MIGRATOR_PASSWORD=dummy
DB_FRONTEND_USER=frontend_app
DB_FRONTEND_PASSWORD=dummy
DB_BACKEND_USER=backend_app
DB_BACKEND_PASSWORD=dummy
RAUTHY_ADMIN_USER=admin
RAUTHY_ADMIN_PASSWORD=dummy
RAUTHY_DB_PASSWORD=dummy
CONF
}

teardown() {
  rm -rf "$FAKE"
}

# TASK-76: OIDC_AUDIENCE_COLLECTOR ist ein :?-Pflichtwert im Compose-Stack und
# steht in required_keys. Fehlt er in der Secrets-Datei, muss stack-up.sh vor
# jedem Containerstart mit einer deutschen FEHLER-Meldung abbrechen - nicht
# erst die Compose-Interpolation oder der Collector zur Laufzeit scheitern.
@test "TASK-76: stack-up.sh bricht ab, wenn OIDC_AUDIENCE_COLLECTOR fehlt" {
  sed -i '/^OIDC_AUDIENCE_COLLECTOR=/d' "$FAKE/config/local-secrets.conf"
  run env -u PGPASSWORD -u OIDC_AUDIENCE_COLLECTOR PATH="$STUB_BIN:$PATH" \
    bash "$FAKE/scripts/stack-up.sh" --timeout 1
  [ "$status" -eq 1 ] \
    || { fail "stack-up.sh endete mit $status statt 1: $output"; return 1; }
  grep -qF 'FEHLER: OIDC_AUDIENCE_COLLECTOR ist in' <<<"$output" \
    || { fail "stack-up.sh nennt OIDC_AUDIENCE_COLLECTOR nicht als fehlend: $output"; return 1; }
  grep -qF "$FAKE/config/local-secrets.conf" <<<"$output" \
    || { fail "FEHLER-Meldung nennt die Secrets-Datei nicht: $output"; return 1; }
  ! grep -qF 'Stack ist bereit' <<<"$output" \
    || { fail "stack-up.sh meldet den Stack trotz fehlender Audience als bereit"; return 1; }
}

@test "M6-T7: stack-up.sh bricht ab, wenn pg_otel oder die Monitor-Rolle in der DB fehlen" {
  run env -u PGPASSWORD PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/stack-up.sh" --timeout 1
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
  run env -u PGPASSWORD PATH="$STUB_BIN:$PATH" DB_STATE='1|1|1' \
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
  # Die Rolle in der DB hat ein anderes Passwort als config/local-secrets.conf
  # (dummy): der Login scheitert an der Passwortpruefung, nicht an Argumenten.
  run env -u PGPASSWORD PATH="$STUB_BIN:$PATH" DB_STATE='1|1|1' \
    MONITOR_ROLE_PASSWORD=dummy-role bash "$FAKE/scripts/stack-up.sh" --timeout 1
  [ "$status" -ne 0 ] \
    || { fail "stack-up.sh lief trotz fehlgeschlagenem Login der Monitor-Rolle erfolgreich durch"; return 1; }
  grep -qE 'FEHLER' <<<"$output" \
    || { fail "stack-up.sh meldet keinen FEHLER: $output"; return 1; }
  grep -qF 'scripts/stack-down.sh --volumes' <<<"$output" \
    || { fail "FEHLER-Meldung weist nicht auf scripts/stack-down.sh --volumes hin: $output"; return 1; }
  ! grep -qF 'Stack ist bereit' <<<"$output" \
    || { fail "stack-up.sh meldet den Stack trotz fehlgeschlagenem Monitor-Login als bereit"; return 1; }
}

@test "M6-T7: stack-up.sh bricht ab, wenn die pg_monitor-Mitgliedschaft fehlt" {
  # pg_otel und Rolle sind da, die Mitgliedschaft in pg_monitor nicht: ohne
  # sie sieht der Collector keine PostgreSQL-Metriken. Das dritte Feld der
  # Zustandsabfrage muss deshalb allein schon abbrechen.
  run env -u PGPASSWORD PATH="$STUB_BIN:$PATH" DB_STATE='1|1|0' \
    bash "$FAKE/scripts/stack-up.sh" --timeout 1
  [ "$status" -ne 0 ] \
    || { fail "stack-up.sh lief trotz fehlender pg_monitor-Mitgliedschaft erfolgreich durch"; return 1; }
  grep -qF 'pg_monitor-Mitgliedschaft' <<<"$output" \
    || { fail "stack-up.sh nennt die fehlende pg_monitor-Mitgliedschaft nicht: $output"; return 1; }
  grep -qF 'scripts/stack-down.sh --volumes' <<<"$output" \
    || { fail "FEHLER-Meldung weist nicht auf scripts/stack-down.sh --volumes hin: $output"; return 1; }
  ! grep -qF 'Stack ist bereit' <<<"$output" \
    || { fail "stack-up.sh meldet den Stack trotz fehlender pg_monitor-Mitgliedschaft als bereit"; return 1; }
}
