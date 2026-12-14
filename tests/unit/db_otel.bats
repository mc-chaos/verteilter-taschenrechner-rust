#!/usr/bin/env bats
# Linting: shellcheck tests/unit/db_otel.bats
# Testing: bats tests/unit/db_otel.bats
# Frameworks: bats, python3, pyyaml
#
# M6/TASK-7 (skeptic): PostgreSQL-pg_otel-Verdrahtung.
# Vertrag: docs/SPECS.md Zeilen 370 (pg_monitor), 390 (pg_otel im db-Image),
# 465/497 (SQLCommenter-traceparent, Logs und Traces ueber pg_otel).
#
# Prover-Vertrag fuer die implementierende Rolle (warden):
#   - services/db/01-init.sh aktiviert die Extension per CREATE EXTENSION.
#   - services/db/01-init.sh legt die Monitoring-Rolle an und vergibt
#     pg_monitor.
#   - podman-compose.yml setzt alle sieben pg_otel-Flags fuer db.
# Kommentare in der Konfiguration zaehlen nicht als Nachweis.

setup() {
  load compose_helpers
  setup_compose_paths
  INIT="$DB_DIR/01-init.sh"
}

@test "M6-T7: Init-Skript aktiviert die pg_otel-Extension (SPECS:390)" {
  required_file "$INIT" || return 1
  # Verankert am Zeilenanfang: eine auskommentierte Zeile erfuellt das nicht.
  # Das Tabellenschema gehoert seit M11 den Migrationen
  # (services/db/migrations/V1__calculations_owner_status.sql) und wird in
  # db_migrations.bats geprueft, nicht mehr hier.
  assert_file_matches "$INIT" '^[[:space:]]*CREATE EXTENSION IF NOT EXISTS pg_otel;' \
    || return 1
}

@test "M6-T7: Init-Skript legt Monitoring-Rolle an und vergibt pg_monitor (SPECS:370)" {
  required_file "$INIT" || return 1
  # Die Anweisungen werden wirklich per psql erzeugt, nicht nur kommentiert.
  assert_file_contains "$INIT" "format('CREATE ROLE %I LOGIN PASSWORD %L'" \
    || return 1
  assert_file_contains "$INIT" "format('GRANT pg_monitor TO %I'" \
    || return 1
  # Beide Anweisungen werden ausgefuehrt (\gexec), nicht nur ausgegeben.
  [ "$(grep -cxF '\gexec' "$INIT")" -ge 2 ] \
    || { fail "CREATE ROLE und GRANT pg_monitor laufen nicht ueber \\gexec"; return 1; }
}

@test "M6-T7: Init-Skript aktualisiert das Monitor-Passwort idempotent (ALTER ROLE)" {
  required_file "$INIT" || return 1
  # Kommentarzeilen fliegen raus, damit ein auskommentiertes ALTER ROLE keinen
  # Nachweis liefert; danach ist das SQL eine Zeile und mehrzeilige Anweisungen
  # werden trotzdem erkannt.
  local sql alter
  sql="$(grep -v '^[[:space:]]*--' "$INIT" | tr '\n' ' ')" || return 1
  alter="$(grep -oE 'ALTER ROLE[^;]*' <<<"$sql" | head -n 1)"
  # Ohne ALTER ROLE setzt nur CREATE ROLE das Passwort: eine bestehende Rolle
  # behielte ein geaendertes OTEL_MONITOR_PASSWORD fuer immer.
  [ -n "$alter" ] \
    || { fail "01-init.sh enthaelt kein ALTER ROLE (Passwort erreicht eine bestehende Monitor-Rolle nie)"; return 1; }
  grep -qE 'LOGIN[[:space:]]+PASSWORD' <<<"$alter" \
    || { fail "ALTER ROLE setzt kein LOGIN PASSWORD: $alter"; return 1; }
  [[ "$alter" == *"monitor_user"* || "$alter" == *"%I"* ]] \
    || { fail "ALTER ROLE adressiert nicht die Monitor-Rolle: $alter"; return 1; }
  [[ "$alter" == *"monitor_password"* || "$alter" == *"%L"* ]] \
    || { fail "ALTER ROLE setzt nicht das Monitor-Passwort: $alter"; return 1; }
  # An eine Existenzpruefung gekoppelt waere die Aktualisierung wirkungslos.
  [[ "$alter" != *"NOT EXISTS"* ]] \
    || { fail "ALTER ROLE haengt an einer Existenzpruefung: $alter"; return 1; }
}

@test "M6-T7: db setzt alle sieben pg_otel-Flags (SPECS:465,497)" {
  local command flag
  command="$(compose_value services.db.command)" \
    || { fail "services.db.command fehlt"; return 1; }
  for flag in \
    'shared_preload_libraries=pg_otel' \
    'otel.otlp_endpoint=http://otel-collector:4318' \
    'otel.service_name=calculator-postgresql' \
    'otel.export_traces=on' \
    'otel.export_logs=on' \
    'otel.sqlcommenter=on'; do
    # Verankert: ein Teilstring wie pg_otel_extra darf kein Flag gruen machen.
    grep -qxF -- "$flag" <<<"$command" \
      || { fail "pg_otel-Flag fehlt: $flag"; return 1; }
  done
  # Der Wert des Batch-Delays ist nicht spezifiziert, das Flag aber schon.
  grep -qE -- 'otel\.otlp_batch_max_delay=[0-9]+' <<<"$command" \
    || { fail "pg_otel-Flag fehlt: otel.otlp_batch_max_delay"; return 1; }
}
