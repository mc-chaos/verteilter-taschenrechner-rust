---
id: TASK-110.8
title: '[story] S8 Anwendungstelemetrie und Trace-Korrelation'
status: To Do
assignee: []
created_date: '2026-12-29T01:22:31Z'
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
ordinal: 236000
workflow_history:
  - at: '2026-12-29T01:22:31Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ergebnis: Core, Backend und Frontend exportieren Metriken, Logs und Spans per OTLP; traceparent wird vom gRPC-Metadatum ueber Worker und Redis-Stream bis zum Consume-Span-Link korreliert. Enthaelt Tasks TASK-110.35 und TASK-110.36.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Alle Telemetriesignale erfuellen SPECS Abschnitt 7
- [ ] #2 Trace-Korrelation ueber die gesamte Kette ist durch Tests belegt
<!-- AC:END -->
