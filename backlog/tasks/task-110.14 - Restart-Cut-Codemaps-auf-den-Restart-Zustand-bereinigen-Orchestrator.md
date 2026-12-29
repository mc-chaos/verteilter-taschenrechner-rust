---
id: TASK-110.14
title: 'Restart-Cut: Codemaps auf den Restart-Zustand bereinigen (Orchestrator)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:03Z'
labels: []
milestone: m-1
dependencies:
  - TASK-109
references:
  - docs/workflow.md
documentation:
  - codemap.md
parent_task_id: TASK-110
priority: high
type: task
ordinal: 242000
workflow_history:
  - at: '2026-12-29T01:23:03Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: orchestrator. Schreibbereich: codemap.md; scripts/codemap.md; .slim/codemap.json; */codemap.md (nur Codemap-Dateien). Entfernt Verweise und Eintraege zu geloeschten App-Pfaden (src; crates; services; proto; config; App-Skripte) aus Root- und Skript-Codemap; aktualisiert .slim/codemap.json ohne Alt-Hashes und alte Worktree-Pfade; ordnet geplante Zielpfade nur als Zielzustand ein. Testart: scripts/check-relative-links.py und Markdown/Lint.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 codemap.md enthaelt keine toten Verweise auf entfernte App-Pfade
- [ ] #2 scripts/codemap.md beschreibt nur erhaltene Pipeline-Skripte
- [ ] #3 .slim/codemap.json ist ohne Alt-Hashes und Alt-Worktree-Pfade aktuell
- [ ] #4 check-relative-links und markdownlint sind gruen
<!-- AC:END -->
