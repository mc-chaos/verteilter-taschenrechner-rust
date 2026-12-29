---
id: TASK-110.25
title: 'Frontend/BFF: Redis; Health; OTLP und Containerfile implementieren (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:54Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.23
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 253000
workflow_history:
  - at: '2026-12-29T01:23:55Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: services/frontend/. Implementiert Redis-XREAD mit 5-s-Wartezeit und 60-s-TTL; Readiness-Felder; Health-Status getrennt fuer DB/MQ und Collector; OTLP-Gateway mit 256 KiB und Content-Type sowie TCP-Relay mit Restart-Backoff; Session-Pflicht fuer OTLP; gehärtetes non-root-Containerfile. Macht die zugehoerigen Tests aus TASK-110.22 gruen ohne Testdateien zu aendern. Testart: cargo fmt/clippy/test und Container-Build.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Redis-XREAD mit 5-s-Wartezeit und 60-s-TTL sowie Readiness-Felder sind implementiert
- [ ] #2 OTLP-Gateway mit 256 KiB und Content-Type sowie Relay mit Restart-Backoff sind implementiert
- [ ] #3 Health unterscheidet DB/MQ von Collector und das Containerfile ist non-root und read-only gehaertet
- [ ] #4 fmt; clippy; Tests und Container-Build sind gruen
<!-- AC:END -->
