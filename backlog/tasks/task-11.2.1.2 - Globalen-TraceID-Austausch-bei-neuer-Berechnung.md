---
id: TASK-11.2.1.2
title: Globalen TraceID-Austausch bei neuer Berechnung
status: Done
assignee: []
created_date: '2026-12-13 11:49'
updated_date: '2026-12-13 12:39'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/observability.md
parent_task_id: TASK-11.2.1
type: feature
ordinal: 31000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Eine neue Berechnung erzeugt eine global austauschbare TraceID
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-13 12:39
---
otel-browser.js führt einen globalen aktuellen Trace-Kontext. setCurrentTraceContext übernimmt beim Start den Nginx-Seiten-Trace; startNewTrace erzeugt bei jeder neuen Berechnung eine frische Trace-ID und tauscht sie global aus (app.js nach erfolgreicher Validierung). withInteractionSpan und tracedFetch verwenden ohne expliziten Parent diesen globalen Kontext, daher laufen ui.calculate, calculator.calculate, records.load und alle Folge-Requests unter derselben neuen Trace-ID. Verifikation: Node-Verhaltenscheck (Seiten-Trace beim Initial-Request, neuer Trace nach startNewTrace, Berechnung und Verlauf in derselben Trace, Folge-Request unter neuem globalen Trace) sowie bats webui_ui/webui_nginx.
---
<!-- COMMENTS:END -->
