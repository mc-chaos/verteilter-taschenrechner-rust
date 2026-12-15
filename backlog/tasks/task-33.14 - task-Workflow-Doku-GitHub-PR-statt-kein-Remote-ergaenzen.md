---
id: TASK-33.14
title: '[task] Workflow-Doku: GitHub-PR statt kein Remote ergaenzen'
status: Done
assignee: []
created_date: '2026-12-15 04:36'
updated_date: '2026-12-15 04:43'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 99000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der Mensch hat den Workflow geaendert: GH Pushes laufen ueber Feature-Branch mit PR zu main (siehe PR #1 und #2). AGENTS.md Abschnitt 1, README.md und docs/workflow.md sagen noch 'kein Remote, keinen Pull Request'. Ist-Zustand dokumentieren: lokale Gates und merge --no-ff bleiben, Veroeffentlichung nach GitHub per Feature-Branch + PR. Remote heisst upstream.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 04:43
---
AGENTS.md, README.md, docs/workflow.md u. a. auf Feature-Branch + GitHub-PR (Remote upstream) umgestellt; lokale Gates bleiben. markdownlint und relative Links 0 Befunde.
---
<!-- COMMENTS:END -->
