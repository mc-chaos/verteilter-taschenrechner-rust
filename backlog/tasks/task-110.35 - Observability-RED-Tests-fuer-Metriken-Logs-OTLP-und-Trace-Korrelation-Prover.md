---
id: TASK-110.35
title: >-
  Observability: RED-Tests fuer Metriken, Logs, OTLP und Trace-Korrelation
  (Prover)
status: To Do
assignee: []
created_date: '2026-12-29T01:40:02Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.15
  - TASK-110.18
  - TASK-110.22
references:
  - docs/SPECS.md
  - docs/observability.md
documentation:
  - docs/SPECS.md
  - docs/observability.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 263000
workflow_history:
  - at: '2026-12-29T01:40:02Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: prover. Schreibbereich: tests/ ohne Manifeste (tests/tests/). Schreibt vor der Implementierung rote Tests fuer Metriknamen/-typen/-labels; Logschema; OTLP-Export; Span-Link; traceparent-Weitergabe; keine Secrets in Logs. Belegt den roten Lauf im Task. Testart: cargo test --manifest-path tests/Cargo.toml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rote Tests decken Metriknamen/-typen/-labels ab
- [ ] #2 Rote Tests decken Logschema; OTLP-Export; Span-Link und traceparent-Weitergabe ab
- [ ] #3 Rote Tests pruefen, dass keine Secrets in Logs landen
- [ ] #4 Die Tests schlagen vor der Implementierung fehl und das Fehlschlagen ist im Task belegt
<!-- AC:END -->
