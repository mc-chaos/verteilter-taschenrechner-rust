---
id: TASK-110.18
title: 'Backend: RED-Tests fuer gRPC, Auth, Worker und Persistenz (Prover)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:24Z'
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
ordinal: 246000
workflow_history:
  - at: '2026-12-29T01:23:24Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: prover. Schreibbereich: tests/ ohne Manifeste (tests/tests/). Schreibt vor der Implementierung rote Tests fuer den gRPC-Vertrag und das 64-KiB-Limit; Token-Pruefung (iss; exp; aud=backend; typ; kein id_token); SOAP/WSDL und /healthz; Worker-Grenzen mit Semaphore und Pending-Limit; Shutdown; DB-Commit vor Redis-Stream; Status/Retention; Fehlerpfade und Redis-Publisher. Belegt den roten Lauf im Task. Testart: cargo test --manifest-path tests/Cargo.toml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rote Tests decken gRPC-Vertrag; Groessenlimit; Auth-Pruefung; SOAP/WSDL und Health ab
- [ ] #2 Rote Tests decken Worker-Grenzen; Shutdown; DB-vor-Redis; Fehlerpfade und Redis-Publisher ab
- [ ] #3 Die Tests schlagen vor der Implementierung fehl und das Fehlschlagen ist im Task belegt
- [ ] #4 Externe Systeme sind kontrolliert durch Fakes ersetzt und echte Vertraege bleiben erhalten
<!-- AC:END -->
