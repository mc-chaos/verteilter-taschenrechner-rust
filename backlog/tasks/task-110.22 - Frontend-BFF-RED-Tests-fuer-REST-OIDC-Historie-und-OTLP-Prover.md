---
id: TASK-110.22
title: 'Frontend/BFF: RED-Tests fuer REST, OIDC, Historie und OTLP (Prover)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:42Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.15
  - TASK-110.16
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 250000
workflow_history:
  - at: '2026-12-29T01:23:43Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: prover. Schreibbereich: tests/ ohne Manifeste (tests/tests/). Schreibt vor der Implementierung rote Tests fuer REST-Vertraege und Validierung; UUIDv4; Fehlerabbildung; gRPC-Client mit 1-s-Connect- und 2-s-Read-Timeout; 64-KiB-Kuerzung; Redis-XREAD mit 5-s-Wartezeit und 60-s-TTL; OIDC-Login/Callback/Logout; HttpOnly/Secure/SameSite-Cookies; Rollen; per-User-Historie; GET /api/results/{id} mit einheitlichem 404; Readiness-Felder; OTLP-Gateway mit 256 KiB und Content-Type sowie Relay mit Restart-Backoff. Belegt den roten Lauf im Task. Testart: cargo test --manifest-path tests/Cargo.toml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rote Tests decken REST-Vertraege; Validierung; UUIDv4; Reihenfolge und Statuscodes ab
- [ ] #2 Rote Tests decken OIDC-Flows; Cookies; Rollen und per-User-Historie mit einheitlichem 404 ab
- [ ] #3 Rote Tests decken gRPC-Timeouts; Statusabbildung; Kuerzung; Redis-XREAD und OTLP-Gateway/Relay ab
- [ ] #4 Die Tests schlagen vor der Implementierung fehl und das Fehlschlagen ist im Task belegt
<!-- AC:END -->
