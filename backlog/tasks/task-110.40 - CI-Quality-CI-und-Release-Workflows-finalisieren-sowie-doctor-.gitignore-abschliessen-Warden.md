---
id: TASK-110.40
title: >-
  CI/Quality: CI- und Release-Workflows finalisieren sowie doctor/.gitignore
  abschliessen (Warden)
status: To Do
assignee: []
created_date: '2026-12-29T01:41:41Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.30
  - TASK-110.34
  - TASK-110.31
references:
  - docs/quality.md
  - docs/project-start.md
documentation:
  - docs/quality.md
parent_task_id: TASK-110
priority: high
type: task
ordinal: 268000
workflow_history:
  - at: '2026-12-29T01:41:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: warden. Schreibbereich: .github/; scripts/; .gitignore; .containerignore; .dockerignore. Reaktiviert den CI-Job robot-auth, passt Release-Workflow an echte Binaries/Manifeste an, prüft Dependabot-Pfade (Cargo in / und /tests) sowie osv-scanner-Lockfiles; doctor.sh/.gitignore finalisiert. Keine Secrets; Pins/SHA-ready. Testart: shellcheck; yamllint; CI-Lint; doctor.sh.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 CI-Job robot-auth ist reaktiviert und grün
- [ ] #2 Release-Workflow passt an echte Binaries/Manifeste
- [ ] #3 Dependabot-Pfade und osv-scanner-Lockfiles sind geprüft
- [ ] #4 shellcheck; yamllint; CI-Lint und doctor.sh sind grün
<!-- AC:END -->
