---
id: TASK-110.5
title: '[story] S5 WebUI und Nginx'
status: To Do
assignee: []
created_date: '2026-12-29T01:22:23Z'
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
ordinal: 233000
workflow_history:
  - at: '2026-12-29T01:22:23Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ergebnis: services/webui liefert statische Oberflaeche (Layout, Zustaende, Barrierefreiheit, Eingabevalidierung) und Nginx mit TLS auf 8140, internem Statusport, API-/Auth-/OTLP-Routing, CSP, Rate-Limits und Trace-Meta. Enthaelt Tasks TASK-110.26 bis TASK-110.28.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 WebUI erfuellt Layout, Validierung, Zustaende und Barrierefreiheit laut SPECS
- [ ] #2 Nginx erfuellt TLS, Routing, Header, Rate-Limits und OTLP-Durchreichung
<!-- AC:END -->
