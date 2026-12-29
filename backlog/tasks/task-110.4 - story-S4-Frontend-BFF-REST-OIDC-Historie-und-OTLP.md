---
id: TASK-110.4
title: '[story] S4 Frontend/BFF: REST, OIDC, Historie und OTLP'
status: To Do
assignee: []
created_date: '2026-12-29T01:22:20Z'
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
ordinal: 232000
workflow_history:
  - at: '2026-12-29T01:22:20Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ergebnis: services/frontend bietet axum-REST, Validierung, gRPC-Client mit Timeouts/Fehlerabbildung, OIDC-Login/Callback/Logout, Rollen- und per-User-Historie, Redis-XREAD, Health, OTLP-Gateway und Relay. Enthaelt Tasks TASK-110.22 bis TASK-110.25.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Frontend erfuellt REST-Vertraege, OIDC-Flows, Rechtepruefung, Historie und OTLP-Gateway
- [ ] #2 Tests und Clippy sind gruen
<!-- AC:END -->
