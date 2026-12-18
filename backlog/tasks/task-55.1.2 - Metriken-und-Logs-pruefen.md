---
id: TASK-55.1.2
title: Metriken und Logs pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:07'
labels: []
dependencies: []
references:
  - docs/observability.md
parent_task_id: TASK-55.1
type: task
ordinal: 165000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Jede Metrik der Tabelle existiert mit Typ und Einheit und Attribute
- [x] #2 Logs tragen das Schema und den Trace-Kontext und keine Secrets
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:07
---
Read-only-Pruefung der Metriken und Logs gegen SPECS.md Abschnitt 7.
Alle fuenf Metriken existieren mit Typ, Einheit und Attributen (calculator.backend.calculations, calculator.backend.compute.duration, calculator.frontend.requests, calculator.frontend.mq_wait.duration, webui.interaction.duration_ms) - Belege in den telemetry.rs-Dateien der Services und der WebUI.
Log-Schema: OTel-LogRecords mit Zeitstempel, Severity-Text und -Nummer, Body, service.name, Logger, Code-Funktion/-Zeile sowie Trace-/Span-ID bei aktivem Kontext.
Secret-Hygiene: keine Tokens, Passwoerter oder Header-Werte in Log-Records (Bearer-Token nur im OTLP-Transport).
Keine Befunde.
AC1 und AC2 erfuellt.
---
<!-- COMMENTS:END -->
