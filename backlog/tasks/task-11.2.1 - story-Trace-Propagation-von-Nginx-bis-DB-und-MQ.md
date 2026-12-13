---
id: TASK-11.2.1
title: '[story] Trace-Propagation von Nginx bis DB und MQ'
status: Done
assignee: []
created_date: '2026-12-13 11:49'
updated_date: '2026-12-13 14:45'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/observability.md
parent_task_id: TASK-11.2
type: task
ordinal: 29000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Trace-Kontext propagiert von Nginx bis DB und MQ
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-13 14:45
---
AC#1 abgehakt: Nachweis durch Done-Blatt-Tasks TASK-11.2.1.1 (Done, AC#1 abgehakt: Nginx-HTML/Browser gleiche TraceID, SQLCommenter/traceparent-Propagation), TASK-11.2.1.2 (Done, AC#1 abgehakt: globaler TraceID-Austausch bei neuer Berechnung) und TASK-11.2.1.3 (Done, AC#1 abgehakt: E2E-Nachweis genau ein Trace pro Durchlauf).
---
<!-- COMMENTS:END -->
