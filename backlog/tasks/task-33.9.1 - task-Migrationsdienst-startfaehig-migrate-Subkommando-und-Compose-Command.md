---
id: TASK-33.9.1
title: '[task] Migrationsdienst startfaehig: migrate-Subkommando und Compose-Command'
status: To Do
assignee: []
created_date: '2026-12-14 16:04'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 84000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der migrate-Dienst startet nicht: podman-compose command [migrate] ersetzt CMD [calc-backend], und das Backend-Binary hat kein migrate-Subkommando (Log tmp/stack-up-task33.9.log Zeile 2998: crun: executable file migrate not found). Smith implementiert das Subkommando (liest MIGRATIONS_DIR und database_url), warden korrigiert command/entrypoint im Compose. Nachweis: migrate-Dienst endet mit Exit 0 gegen die lokale DB.
<!-- SECTION:DESCRIPTION:END -->
