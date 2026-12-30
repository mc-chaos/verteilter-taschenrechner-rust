---
id: TASK-110.31
title: >-
  Config/Stack-Skripte: env-template; Bootstrap/E2E/Robot-Runner und
  Hilfsskripte (Warden)
status: To Do
assignee: []
created_date: '2026-12-29T01:39:36Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.30
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 259000
workflow_history:
  - at: '2026-12-29T01:39:36Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: warden. Schreibbereich: config/ (env-template; kein local-secrets) und App-Skripte in scripts/. Erstellt config/env-template als Bridge; stack-up/stack-down; Bootstrap-/E2E-/Robot-Runner; Leaf-/Collector-Hilfsskripte mit Fail-fast und projektlokalen Temp-Pfaden. config/local-secrets.conf bleibt lokal und unversioniert. Testart: shellcheck; doctor.sh; ratsam stack_down.* Bats.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 config/env-template existiert als Bridge ohne Secrets
- [ ] #2 Stack-; Bootstrap-; E2E- und Robot-Runner sowie Leaf-/Collector-Hilfsskripte existieren mit Fail-fast
- [ ] #3 config/local-secrets.conf bleibt lokal und unversioniert
- [ ] #4 shellcheck und doctor.sh sind gruen
<!-- AC:END -->
