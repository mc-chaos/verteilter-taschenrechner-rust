---
id: TASK-33.9.1
title: '[task] Migrationsdienst startfaehig: migrate-Subkommando und Compose-Command'
status: Done
assignee: []
created_date: '2026-12-14 16:04'
updated_date: '2026-12-14 16:16'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 84000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der migrate-Dienst startet nicht: podman-compose command [migrate] ersetzt CMD [calc-backend], und das Backend-Binary hat kein migrate-Subkommando (Log tmp/stack-up-task33.9.log Zeile 2998: crun: executable file migrate not found). Smith implementiert das Subkommando (liest MIGRATIONS_DIR und database_url), warden korrigiert command/entrypoint im Compose. Nachweis: migrate-Dienst endet mit Exit 0 gegen die lokale DB.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 16:16
---
migrate-Dienst repariert: calc-backend migrate liest MIGRATIONS_DIR, wendet V1-V3 geordnet in Transaktionen an, protokolliert in schema_migrations idempotent; Compose-Command [calc-backend, migrate]. Reallauf gegen Wegwerf-Postgres: Erstlauf 0, Wiederholung 0, Fehlerfaelle je 1. Unit-Tests 6/6. Offen: Grossschreibung des Env-Namens (Sentinel-Allowlist noetig), E2E-Abnahme.
---
<!-- COMMENTS:END -->
