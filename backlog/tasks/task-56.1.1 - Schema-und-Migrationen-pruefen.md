---
id: TASK-56.1.1
title: Schema und Migrationen pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:07'
labels: []
dependencies: []
references:
  - services/db/migrations
parent_task_id: TASK-56.1
type: task
ordinal: 168000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Tabellen und Constraints und Indizes sind gegen SPECS.md Abschnitt 5 abgeglichen
- [x] #2 Der Migrationspfad vom leeren Volume bis heute ist vollstaendig nachvollzogen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:07
---
Read-only-Pruefung von Schema und Migrationen gegen SPECS.md Abschnitt 5.
Schema: 11 Spalten, 3 Constraints (PK, operator-CHECK, chk_no_div_zero, chk_calculations_status), 2 Indizes - vollstaendig abgestimmt.
Migrationskette: V1 vollstaendig und idempotent; V2 bedingt idempotent (auf leerem Volume lauffaehig, fuer Bestandsdaten ist PGOPTIONS mit app.admin_sub noetig); V3 idempotent. Pfad vom leeren Volume: 01-init.sh -> migrate (V1-V3) -> Rollen/Grants.
Anwendung: postgres_store.rs und db_reader.rs erwarten nur existierende Spalten.
Befunde:
F-01 mittel - V2 bricht ohne admin_sub bei NULL-Eintraegen ab (V2:16-19).
F-02 niedrig - V1-Update auf status ist auf leerem Volume ein No-op (V1:26).
F-03 niedrig - kein Einzelindex auf owner_sub (V3:1-9).
F-04 mittel - kein DEFAULT fuer owner_sub/status, per NOT NULL durchgesetzt (korrekt umgesetzt).
F-05 niedrig - Rollen/Grants decken migrator, frontend_app (nur SELECT), backend_app ab (roles.sql:69-128).
AC1 und AC2 erfuellt (V2-Einschraenkung dokumentiert).
---
<!-- COMMENTS:END -->
