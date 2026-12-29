---
id: TASK-110.38
title: 'E2E: vollständige Playwright-E2E-Suite gegen Compose-Stack (Prover)'
status: To Do
assignee: []
created_date: '2026-12-29T01:40:29Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.37
  - TASK-110.28
  - TASK-110.25
  - TASK-110.33
references:
  - docs/SPECS.md
  - docs/testing.md
documentation:
  - docs/SPECS.md
  - docs/testing.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 266000
workflow_history:
  - at: '2026-12-29T01:40:30Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: prover. Schreibbereich: tests/e2e/. Schreibt vor der Implementierung (RED) und dann umsetzend die vollständige E2E-Suite (Health; Layout; Operatoren; Dezimalgenauigkeit; Historie; Rollen; Login/Logout; TLS; OTLP-Zähler; keine fehlgeschlagenen Spans) gegen den Compose-Stack via TLS-Endpoint https://localhost:8140. Lokal ausgeführt, nicht im CI. Testart: Playwright-E2E.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 E2E-Suite deckt Health; Layout; alle vier Operatoren und Dezimalgenauigkeit ab
- [ ] #2 E2E prüft Historie; Rollen; Login/Logout und mehr als zehn Berechnungen je Nutzer
- [ ] #3 Collector meldet angenommene Spans; Metrikpunkte und LogRecords ohne fehlgeschlagene Spans
- [ ] #4 E2E läuft lokal gegen den Compose-Stack via https://localhost:8140 und ist grün
<!-- AC:END -->
