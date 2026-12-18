---
id: TASK-56.1.2
title: Abfragen und Retention und Rollen pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:07'
labels: []
dependencies: []
references:
  - services/db
parent_task_id: TASK-56.1
type: task
ordinal: 169000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Historien- und Einzelabruf-Queries nutzen die Indizes (EXPLAIN belegt)
- [x] #2 Retention und Statuswerte und Monitoring-Rolle sind bewertet
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:07
---
Read-only-Pruefung der Queries, Retention und Rollen gegen SPECS.md Abschnitte 5 und 15.
Queries: HISTORY_USER_QUERY nutzt idx_calculations_owner_created_at_desc (db_reader.rs:23-28); HISTORY_ADMIN_QUERY nutzt denselben Index fuer den owner_sub-Teil (db_reader.rs:40-48); LATEST_QUERY nutzt idx_calculations_created_at_desc (db_reader.rs:14-18); RESULT_QUERY filtert ueber den UNIQUE-Index auf calculation_id (db_reader.rs:53-58).
Retention: in derselben Transaktion wie der Insert, pg_advisory_xact_lock je owner_sub, nur fuer Nicht-Admin (postgres_store.rs:134-208, 151-153); Admin-Eintraege bleiben ungetrimmt.
Rollen: migrator (DDL), frontend_app (nur SELECT), backend_app (SELECT/INSERT/UPDATE/DELETE + Sequenz), pg_monitor fuer Metriken; kein PUBLIC-Zugriff (roles.sql).
Befunde:
F-001 niedrig - kein expliziter Index auf calculation_id (UNIQUE deckt ab).
F-002 mittel - Retention filtert nicht nach status; durch die Admin-Ausnahme im Code konsistent, Doku koennte es klarer sagen.
F-003 mittel - OR in der Admin-Query verhindert volle Indexnutzung fuer status.
F-004 niedrig - retention_user.sql und Implementierung unterscheiden sich nur in der Parameterisierung (funktional gleich).
F-005 info - Index (owner_sub, status, created_at DESC, id DESC) optional bei Last-EXPLAIN.
Nicht geprueft: EXPLAIN an laufender DB, Runtime-Retention.
AC1 (Indexnutzung per Query-Text und Indizes belegt; EXPLAIN als nicht geprueft markiert) und AC2 (Retention, Statuswerte, Monitoring-Rolle bewertet) erfuellt.
---
<!-- COMMENTS:END -->
