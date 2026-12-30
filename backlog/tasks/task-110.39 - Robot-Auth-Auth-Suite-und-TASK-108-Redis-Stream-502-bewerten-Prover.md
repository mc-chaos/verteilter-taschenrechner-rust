---
id: TASK-110.39
title: 'Robot-Auth: Auth-Suite und TASK-108 (Redis-Stream-502) bewerten (Prover)'
status: To Do
assignee: []
created_date: '2026-12-29T01:41:02Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.37
  - TASK-110.32
  - TASK-110.34
references:
  - docs/SPECS.md
  - docs/testing.md
documentation:
  - docs/testing.md
parent_task_id: TASK-110
priority: medium
type: bug
ordinal: 267000
workflow_history:
  - at: '2026-12-29T01:41:02Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: prover. Schreibbereich: tests/robot/ (Robot-Suite). Errichtet die Robot-Auth-Suite (anonymer 401/Bearer-Challenge; Login/Logout; Nutzerwechsel; getrennte Historien; Diagnose-Logs vor Teardown) und bewertet TASK-108 im Restart-v2-Kontext: Entweder den Redis-Stream-502-Flake im neuen Redis-Reader/Publisher reproduzieren und beheben mit neuem Nachweis, oder als durch Neuaufbau überholt begründet schliessen. Nicht stillschweigend schliessen. Testart: Robot-Auth; TASK-108 Nachweis.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Robot-Auth-Suite ist gegen den neuen Compose-Stack aufgebaut und läuft
- [ ] #2 TASK-108 ist im Restart-v2-Kontext bewertet und dokumentiert abgeschlossen (behebt oder überholt)
- [ ] #3 Anonymer 401; Bearer-Challenge; Login/Logout; Nutzerwechsel und getrennte Historien sind abgedeckt
- [ ] #4 Diagnose-Logs vor Teardown sind erfasst
<!-- AC:END -->
