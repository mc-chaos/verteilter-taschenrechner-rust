---
id: TASK-110.3
title: '[story] S3 Backend: gRPC, Auth, Worker und Persistenz'
status: To Do
assignee: []
created_date: '2026-12-29T01:22:17Z'
labels: []
milestone: m-1
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: task
ordinal: 231000
workflow_history:
  - at: '2026-12-29T01:22:18Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ergebnis: services/backend implementiert gRPC auf 50051, SOAP/WSDL und Health auf 8001, Token-Pruefung aud=backend, Worker mit Grenzen/Shutdown, PostgreSQL vor Redis-Stream, Status/Retention und Container-Haertung. Enthaelt Tasks TASK-110.18 bis TASK-110.21.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Backend erfuellt gRPC-Vertrag, Auth-Pruefung, Worker-Grenzen, DB-vor-Redis und Container-Haertung
- [ ] #2 Tests, Clippy und Container-Build sind gruen
<!-- AC:END -->
