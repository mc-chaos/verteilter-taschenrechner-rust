#!/usr/bin/env bash
# Linting: shellcheck services/db/02-roles.sh
# Testing: podman-compose -f podman-compose.yml up db (frisches Volume)
# Frameworks: PostgreSQL 16, psql
#
# Init-Hook nach 01-init.sh: legt die Anwendungsrollen aus
# services/db/roles/roles.sql an, bevor der einmalige Migrationsdienst laeuft.
# Das Skript laeuft nur beim ersten Start auf einem leeren Datenverzeichnis;
# auf einem bestehenden Volume siehe services/db/roles/README.md.
set -euo pipefail

: "${POSTGRES_USER:?POSTGRES_USER fehlt}"
: "${POSTGRES_DB:?POSTGRES_DB fehlt}"

readonly ROLES_SQL=/roles/roles.sql
if [[ ! -r "${ROLES_SQL}" ]]; then
    printf 'FEHLER: %s fehlt oder ist nicht lesbar.\n' "${ROLES_SQL}" >&2
    exit 1
fi

# roles.sql liest die DB_*-Werte per \getenv aus der Umgebung; sie stehen
# damit nicht in der Prozessliste. Die Init-Verbindung laeuft ueber den
# lokalen Socket als Superuser (POSTGRES_USER).
psql --set ON_ERROR_STOP=1 \
    --username "${POSTGRES_USER}" \
    --dbname "${POSTGRES_DB}" \
    --file "${ROLES_SQL}"
