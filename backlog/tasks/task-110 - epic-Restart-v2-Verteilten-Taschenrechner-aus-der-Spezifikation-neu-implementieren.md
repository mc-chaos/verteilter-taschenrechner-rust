---
id: TASK-110
title: >-
  [epic] Restart v2: Verteilten Taschenrechner aus der Spezifikation neu
  implementieren
status: To Do
assignee: []
created_date: '2026-12-29T01:21:54Z'
labels: []
milestone: m-1
dependencies: []
references:
  - docs/SPECS.md
  - docs/architecture.md
  - docs/security.md
  - docs/observability.md
documentation:
  - docs/SPECS.md
  - docs/architecture.md
priority: high
type: task
ordinal: 228000
workflow_history:
  - at: '2026-12-29T01:21:55Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Epic fuer Workroot TASK-2 (Restart v2): alle bisherigen Software-Artefakte des Taschenrechners werden entfernt und der Dienst gemaess docs/SPECS.md, ADR-0002, ADR-0003 und PDR-0002 neu aufgebaut. Dokumentation, ADRs, PDRs, README, Workflow und Pipeline bleiben erhalten. Stories S1-S9 decken Cut/Governance, calc-core, Backend, Frontend/BFF, WebUI/Nginx, DB/Redis/Compose, Auth/IdP/TLS/Collector, Telemetrie/Trace-Korrelation und Tests/E2E/CI/Doku ab. Exit-Kriterien: SPECS Abschnitte 1 bis 15 erfuellt, alle Tasks Done, TASK-108 bewertet, Pflichtgates und CI gruen, Doku beschreibt den Ist-Zustand.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 SPECS Abschnitte 1 bis 15 sind umgesetzt und durch Tests belegt
- [ ] #2 Alle Stories S1 bis S9 und ihre Tasks sind abgeschlossen und Done
- [ ] #3 TASK-108 ist im Restart-v2-Kontext bewertet und dokumentiert abgeschlossen
- [ ] #4 Alle Pflichtgates und CI sind gruen und die Dokumentation beschreibt den Ist-Zustand
<!-- AC:END -->
