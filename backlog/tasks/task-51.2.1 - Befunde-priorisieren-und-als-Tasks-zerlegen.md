---
id: TASK-51.2.1
title: Befunde priorisieren und als Tasks zerlegen
status: Done
assignee: []
created_date: '2026-12-17 20:36'
updated_date: '2026-12-17 21:15'
labels: []
dependencies: []
references:
  - docs/architecture.md
parent_task_id: TASK-51.2
type: task
ordinal: 148000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Jeder Befund hat Schweregrad und eine ausfuehrende Rolle
- [ ] #2 Wiederholte oder veraltete Befunde sind zusammengefasst
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-17 21:15
---
Priorisierung der Befunde aus TASK-51.1.1 und TASK-51.1.2:
- F1 (WEBUI_PORT 8444 lokal vs. 8443 dokumentiert) - Doku-/Konfigurationsklaerung.
- Publish-Fehler nach DB-Commit - echte Inkonsistenz.
- Shutdown ohne Deadline - Betriebsrisiko.
- Absturz nach 202 vor Worker-Start - Nutzer wartet bis Timeout.
- Fehlercodes Rechen- vs. Publikationsfehler - Diagnose.
Als spezifikationsgegeben eingestuft und NICHT als Task angelegt: 5000-ms-Wartefenster, MAXLEN 1 mit EXPIRE 60, Semaphore-/Pending-Limits. Sie stehen im Vertrag (SPECS Abschnitt 5) und sind Kandidaten fuer eine bewusste Spec-Entscheidung.
Folge-Tasks angelegt: TASK-69, TASK-70, TASK-71, TASK-72, TASK-73.
---
<!-- COMMENTS:END -->
