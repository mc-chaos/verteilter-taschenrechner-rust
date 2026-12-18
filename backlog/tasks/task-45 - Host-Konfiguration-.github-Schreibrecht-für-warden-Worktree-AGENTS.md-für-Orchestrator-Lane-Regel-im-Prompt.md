---
id: TASK-45
title: >-
  Host-Konfiguration: .github-Schreibrecht für warden, Worktree-AGENTS.md für
  Orchestrator, Lane-Regel im Prompt
status: Done
assignee: []
created_date: '2026-12-15 20:58'
updated_date: '2026-12-15 21:00'
labels: []
dependencies: []
type: chore
ordinal: 115000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reflect-Feedback: warden braucht Schreibrecht auf .github/** (bisher nur .github/workflows/**), der Orchestrator edit/write/apply_patch auf AGENTS.md in Worktrees, und der Orchestrator-Prompt eine harte Regel, Lane-Ergebnisse erst nach git log/worktree list zu bewerten.

Geänderte Dateien: .opencode/oh-my-opencode-slim.json (warden edit/write/apply_patch, orchestrator edit/write/apply_patch), .opencode/oh-my-opencode-slim/orchestrator_append.md (neu), AGENTS.md (Abschnitt 1, Merge-Trailer).
<!-- SECTION:DESCRIPTION:END -->
