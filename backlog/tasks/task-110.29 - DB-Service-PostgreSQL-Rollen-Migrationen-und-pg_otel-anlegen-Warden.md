---
id: TASK-110.29
title: 'DB-Service: PostgreSQL, Rollen, Migrationen und pg_otel anlegen (Warden)'
status: To Do
assignee: []
created_date: '2026-12-29T01:39:14Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.10
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 257000
workflow_history:
  - at: '2026-12-29T01:39:14Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: warden. Schreibbereich: services/db/ und Cargo.toml/Cargo.lock nur falls das Wurzelmanifest in dieser Lane veraendert wird (ansonsten Smith). Erstellt den PostgreSQL-Service mit Init-Skripten, DB-Rollen (Migrator; Frontend; Backend), versionierten Migrationen fuer Schema/Owner/Status/Indizes/Alt-Daten, scram-sha-256, Named Volume und pg_otel. Enthaelt keine Secrets; Alt-Daten bleiben erhalten. Macht die db_* Bats gruen ohne App-Bats zu veraendern. Testart: bats tests/unit/db_* und smith_proto_scope.bats nur soweit betroffen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 PostgreSQL-Service mit Image; Init-Skripten und Named Volume ist in services/db/ angelegt
- [ ] #2 DB-Rollen Migrator/Frontend/Backend sowie versionierte Migrationen für Schema/Owner/Status/Indizes/Alt-Daten existieren
- [ ] #3 scram-sha-256 ist genutzt und pg_otel eingebunden
- [ ] #4 Keine Secrets im Repository und Alt-Daten bleiben erhalten
<!-- AC:END -->
