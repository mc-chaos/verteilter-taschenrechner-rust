---
id: TASK-110.36
title: >-
  Observability: OTLP/Telemetry in Core, Backend und Frontend implementieren
  (Smith)
status: To Do
assignee: []
created_date: '2026-12-29T01:40:08Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.35
  - TASK-110.21
  - TASK-110.25
references:
  - docs/SPECS.md
  - docs/observability.md
documentation:
  - docs/SPECS.md
  - docs/observability.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 264000
workflow_history:
  - at: '2026-12-29T01:40:08Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: crates/calc-core/; services/backend/; services/frontend/. Implementiert OTLP-Exporter in Core/Backend/Frontend; In-Process-Snapshot; Logs/Spans/Metriken; Fehlerpfade; Shutdown-Flush; Traceparent gRPC->Worker->Redis->Consume-Span-Link. Macht die zugehoerigen Tests aus TASK-110.35 gruen ohne Testdateien zu aendern. Testart: cargo fmt/clippy/test.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OTLP-Exporter ist in Core; Backend und Frontend eingebunden
- [ ] #2 Logs; Spans und Metriken sind implementiert und Fehlerpfade behandelt
- [ ] #3 Shutdown-Flush und Traceparent-Korrelation gRPC->Worker->Redis->Consume-Span-Link funktionieren
- [ ] #4 fmt; clippy und die zugehoerigen Tests sind gruen
<!-- AC:END -->
