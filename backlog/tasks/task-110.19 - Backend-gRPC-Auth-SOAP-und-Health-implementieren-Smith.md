---
id: TASK-110.19
title: 'Backend: gRPC; Auth; SOAP und Health implementieren (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:29Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.18
  - TASK-110.17
references:
  - docs/SPECS.md
  - docs/adr-0003-grpc-backend.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 247000
workflow_history:
  - at: '2026-12-29T01:23:29Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: proto/; services/backend/; Cargo.toml; Cargo.lock (Wurzelmanifest-Lane beachten). Implementiert proto/calculator.proto; gRPC h2c auf Port 50051 mit 64-KiB-Limit; Bearer-Token-Pruefung (iss; exp; aud=backend; typ; kein id_token); UNAUTHENTICATED bei Fehlern; SOAP/WSDL und /healthz auf Port 8001. Macht die zugehoerigen roten Tests aus TASK-110.18 gruen ohne Testdateien zu aendern. Testart: cargo fmt/clippy/test.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 proto/calculator.proto entspricht SPECS Abschnitt 4 und das Backend implementiert h2c-gRPC auf Port 50051 mit 64-KiB-Limit
- [ ] #2 Bearer-Token werden mit iss; exp; aud und typ geprueft; ungueltige oder fehlende Token liefern UNAUTHENTICATED und id_token wird abgelehnt
- [ ] #3 SOAP/WSDL auf Port 8001 und /healthz sind implementiert
- [ ] #4 fmt; clippy und die zugehoerigen Tests sind gruen
<!-- AC:END -->
