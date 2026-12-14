---
id: TASK-33.8.3
title: '[task] DB: Migrationen, owner_sub/owner_name/status, Index, Rollen, Alt-Daten'
status: Done
assignee: []
created_date: '2026-12-14 11:57'
updated_date: '2026-12-14 14:03'
labels: []
dependencies: []
parent_task_id: TASK-33.8
ordinal: 77000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle smith
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 14:03
---
DB-Schema und Rollen umgesetzt: Migrationen V1-V3 (owner_sub/owner_name/status, Index), roles.sql (migrator/frontend_app/backend_app), Alt-Daten-Zuordnung ueber app.admin_sub, history_user/history_admin/retention_user; Bats 19/19 inkl. Mutations-Gegenproben. Offen fuer 33.8.8: admin-Sub-Wert, migrate-Subkommando muss MIGRATIONS_DIR lesen, roles.sql auf bestehendem Volume einmalig manuell.
---
<!-- COMMENTS:END -->
