#!/usr/bin/env bash
# Linting: shellcheck services/db/01-init.sh
# Testing: podman-compose -f podman-compose.yml up db (frisches Volume)
# Frameworks: PostgreSQL 16, pg_otel
#
# Erstinitialisierung der Anwendungsdatenbank: exakt das Schema aus
# docs/SPECS.md §5 sowie die Least-Privilege-Monitoring-Rolle mit pg_monitor
# fuer den OpenTelemetry-Collector. Das Skript laeuft nur beim ersten Start
# auf einem leeren Datenverzeichnis.
set -euo pipefail

: "${POSTGRES_USER:?POSTGRES_USER fehlt}"
: "${POSTGRES_DB:?POSTGRES_DB fehlt}"
: "${OTEL_MONITOR_USER:?OTEL_MONITOR_USER fehlt}"
: "${OTEL_MONITOR_PASSWORD:?OTEL_MONITOR_PASSWORD fehlt}"

# Das Monitor-Passwort steht nicht in der Prozessliste: psql liest es im
# Skript per \getenv aus PGPASSWORD. Fuer die lokale Socket-Verbindung des
# Einstiegspunkts ist PGPASSWORD ohne Bedeutung.
PGPASSWORD="${OTEL_MONITOR_PASSWORD}" psql --set ON_ERROR_STOP=1 \
    --username "${POSTGRES_USER}" \
    --dbname "${POSTGRES_DB}" \
    --set monitor_user="${OTEL_MONITOR_USER}" <<'SQL'
\getenv monitor_password PGPASSWORD

-- pg_otel wird im Containerfile nach /usr/lib/postgresql/16/lib und
-- /usr/share/postgresql/16/extension installiert. Die Extension braucht kein
-- eigenes Schema; sie landet wie ueblich in public. Der Init-Lauf verbindet
-- sich als POSTGRES_USER (Superuser des postgres-Images), damit CREATE
-- EXTENSION die Kontrolldatei laden darf.
CREATE EXTENSION IF NOT EXISTS pg_otel;

CREATE TABLE IF NOT EXISTS calculations (
    id BIGSERIAL PRIMARY KEY,
    calculation_id UUID NOT NULL UNIQUE,
    operand_a NUMERIC(24, 10) NOT NULL,
    operator VARCHAR(1) NOT NULL CHECK (operator IN ('+', '-', '*', '/')),
    operand_b NUMERIC(24, 10) NOT NULL,
    result NUMERIC(36, 10) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_no_div_zero CHECK (NOT (operator = '/' AND operand_b = 0))
);

CREATE INDEX IF NOT EXISTS idx_calculations_created_at_desc
    ON calculations (created_at DESC, id DESC);

-- Monitoring-Rolle des Collectors: nur lesend, mit pg_monitor.
SELECT format('CREATE ROLE %I LOGIN PASSWORD %L', :'monitor_user', :'monitor_password')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'monitor_user')
\gexec

SELECT format('GRANT pg_monitor TO %I', :'monitor_user')
WHERE NOT EXISTS (
    SELECT 1
    FROM pg_auth_members m
    JOIN pg_roles r ON r.oid = m.roleid
    JOIN pg_roles u ON u.oid = m.member
    WHERE r.rolname = 'pg_monitor' AND u.rolname = :'monitor_user'
)
\gexec

-- Das Passwort wird auch fuer eine bereits bestehende Rolle gesetzt: CREATE
-- ROLE ueberspringt vorhandene Rollen, ein geaendertes
-- OTEL_MONITOR_PASSWORD erreichte sie sonst nie. ALTER ROLE ist idempotent
-- und laeuft deshalb ohne Existenzpruefung. Schlaegt es fehl, bricht
-- ON_ERROR_STOP den Init-Lauf ab, statt still weiterzulaufen.
SELECT format('ALTER ROLE %I WITH LOGIN PASSWORD %L', :'monitor_user', :'monitor_password')
\gexec
SQL
