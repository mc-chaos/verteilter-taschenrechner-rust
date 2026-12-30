---
id: TASK-110.23
title: 'Frontend/BFF: REST; Validierung und gRPC-Client implementieren (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:46Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.22
  - TASK-110.19
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 251000
workflow_history:
  - at: '2026-12-29T01:23:47Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: services/frontend/; Cargo.toml; Cargo.lock (Wurzelmanifest-Lane beachten). Implementiert axum-REST auf Port 8000 mit Reihenfolge; Validierung; UUIDv4; Statuscodes und detail-Texten gemaess SPECS Abschnitt 3/4/5; gRPC-Client mit 1-s-Connect- und 2-s-Read-Timeout; Fehlerabbildung 502/504/503; 64-KiB-Kuerzung. Macht die zugehoerigen roten Tests aus TASK-110.22 gruen ohne Testdateien zu aendern. Testart: cargo fmt/clippy/test.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 axum-REST implementiert Reihenfolge; Validierung; UUIDv4 und die Statuscodes sowie detail-Texte laut SPECS Abschnitt 3
- [ ] #2 gRPC-Client nutzt 1-s-Connect- und 2-s-Read-Timeout und bildet Fehler auf 502/504/503 ab
- [ ] #3 64-KiB-Kuerzung und Request-Groessenlimits sind umgesetzt
- [ ] #4 fmt; clippy und die zugehoerigen Tests sind gruen
<!-- AC:END -->
