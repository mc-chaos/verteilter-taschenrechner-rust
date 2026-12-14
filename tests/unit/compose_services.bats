#!/usr/bin/env bats
# Linting: shellcheck tests/unit/compose_services.bats
# Testing: bats tests/unit/compose_services.bats
# Frameworks: bats, python3, pyyaml
#
# TASK-19, Abnahmekriterien 3 und 4: PostgreSQL mit pg_otel und Init-Schema
# sowie Redis mit Passwortschutz.
# Vertrag: docs/SPECS.md §5 (PostgreSQL-Schema), §6 (Container-Tabelle) und
# §7 (PostgreSQL/Redis-Receiver), docs/observability.md und
# docs/security.md (Container-Haertung, Secrets).
#
# Prover-Vertrag fuer die implementierende Rolle (warden):
#   - services/db/Containerfile: FROM eines PostgreSQL-16.6-Images
#     (bookworm) mit pg_otel.
#   - services/db/migrations/: exakt das Schema aus docs/SPECS.md §5;
#     services/db/01-init.sh legt nur pg_otel und die Monitoring-Rolle an.
#   - podman-compose.yml: db mountet calc_pgdata:/var/lib/postgresql/data
#     und das Init-Skript nach /docker-entrypoint-initdb.d/; mq ist
#     redis:7.4.1-alpine mit Digest-Pin und requirepass aus REDIS_PASSWORD.
# Kommentare in der Konfiguration zaehlen nicht als Nachweis.

setup() {
  load compose_helpers
  setup_compose_paths
}

@test "AC3: db wird aus services/db gebaut und nutzt ein gepinntes PostgreSQL 16.6 mit pg_otel" {
  assert_compose_value services.db.build.context "./services/db" || return 1
  local containerfile="$DB_DIR/Containerfile"
  required_file "$containerfile" || return 1
  assert_file_matches "$containerfile" '^[[:space:]]*FROM[[:space:]]+[^[:space:]]*postgres:16\.6-bookworm' \
    || return 1
  assert_file_matches "$containerfile" 'pg_otel' || return 1
  ! grep -qE '^[[:space:]]*FROM[[:space:]]+.*:latest' "$containerfile" \
    || { fail "db-Image nutzt latest"; return 1; }
}

@test "AC3: db laedt pg_otel und exportiert an den Collector" {
  local command
  command="$(compose_value services.db.command)" \
    || { fail "services.db.command fehlt"; return 1; }
  grep -qF 'shared_preload_libraries=pg_otel' <<<"$command" \
    || { fail "pg_otel wird nicht vorgeladen: $command"; return 1; }
  grep -qE 'otel\.otlp_endpoint=http://otel-collector:4318' <<<"$command" \
    || { fail "pg_otel zeigt nicht auf den Collector: $command"; return 1; }
  grep -qF 'otel.service_name=calculator-postgresql' <<<"$command" \
    || { fail "pg_otel nutzt nicht den Service-Namen calculator-postgresql"; return 1; }
}

@test "AC3: db nutzt das Named Volume calc_pgdata" {
  yaml_value "$COMPOSE" volumes.calc_pgdata >/dev/null \
    || { fail "Named Volume calc_pgdata fehlt"; return 1; }
  assert_compose_value services.db.volumes.0 "calc_pgdata:/var/lib/postgresql/data" \
    || return 1
}

@test "AC3: Init-Skript ist eingebunden; calculations-Schema liegt in den Migrationen" {
  local init="$DB_DIR/01-init.sh"
  required_file "$init" || return 1
  assert_compose_matches services.db.volumes.1 '/docker-entrypoint-initdb\.d/01-init\.sh(:ro,Z)?$' \
    || return 1
  # Der Migrationsdienst sieht die Schema-Dateien ueber genau diesen Mount.
  assert_compose_value services.migrate.volumes.0 "./services/db/migrations:/migrations:ro,Z" \
    || return 1

  # 01-init.sh liefert nur noch pg_otel und die Monitorrolle; ein dort
  # verbliebenes Tabellenschema waere eine zweite, driftende Quelle.
  assert_file_matches "$init" '^[[:space:]]*CREATE EXTENSION IF NOT EXISTS pg_otel;' \
    || return 1

  local v1 v3 expected actual
  v1="$(find "$DB_DIR/migrations" -maxdepth 1 -type f -name 'V1__*.sql' -print -quit)"
  v3="$(find "$DB_DIR/migrations" -maxdepth 1 -type f -name 'V3__*.sql' -print -quit)"
  [ -n "$v1" ] && [ -n "$v3" ] \
    || { fail "V1 oder V3 fehlt unter $DB_DIR/migrations"; return 1; }

  # Tabelle exakt wie docs/SPECS.md §5 (V1).
  expected="$(printf '%s\n' \
    'CREATE TABLE IF NOT EXISTS calculations (' \
    'id BIGSERIAL PRIMARY KEY,' \
    'calculation_id UUID NOT NULL UNIQUE,' \
    'operand_a NUMERIC(24, 10) NOT NULL,' \
    "operator VARCHAR(1) NOT NULL CHECK (operator IN ('+', '-', '*', '/'))," \
    'operand_b NUMERIC(24, 10) NOT NULL,' \
    'result NUMERIC(36, 10) NOT NULL,' \
    'created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),' \
    "CONSTRAINT chk_no_div_zero CHECK (NOT (operator = '/' AND operand_b = 0))" \
    ');' \
    | tr -s '[:space:]' ' ')"
  actual="$(tr -s '[:space:]' ' ' <"$v1")"
  grep -qF -- "$expected" <<<"$actual" \
    || { fail "Tabellenschema in $v1 weicht von docs/SPECS.md §5 ab"; return 1; }

  # Indizes exakt wie docs/SPECS.md §5 (V3).
  expected="$(printf '%s\n' \
    'CREATE INDEX IF NOT EXISTS idx_calculations_created_at_desc' \
    'ON calculations (created_at DESC, id DESC);' \
    'CREATE INDEX IF NOT EXISTS idx_calculations_owner_created_at_desc' \
    'ON calculations (owner_sub, created_at DESC, id DESC);' \
    | tr -s '[:space:]' ' ')"
  actual="$(tr -s '[:space:]' ' ' <"$v3")"
  grep -qF -- "$expected" <<<"$actual" \
    || { fail "Indizes in $v3 weichen von docs/SPECS.md §5 ab"; return 1; }
}

@test "AC4: mq ist gepinntes Redis 7.4.1 mit Digest und Passwortschutz aus REDIS_PASSWORD" {
  assert_compose_matches services.mq.image \
    '^docker\.io/library/redis:7\.4\.1-alpine@sha256:[0-9a-f]{64}$' || return 1
  local command
  command="$(compose_value services.mq.command)" \
    || { fail "services.mq.command fehlt"; return 1; }
  grep -qF 'requirepass' <<<"$command" \
    || { fail "Redis startet ohne requirepass: $command"; return 1; }
  grep -qE '\$\$?REDIS_PASSWORD' <<<"$command" \
    || { fail "Redis-Passwort kommt nicht aus REDIS_PASSWORD (Wert: ${command})"; return 1; }
}
