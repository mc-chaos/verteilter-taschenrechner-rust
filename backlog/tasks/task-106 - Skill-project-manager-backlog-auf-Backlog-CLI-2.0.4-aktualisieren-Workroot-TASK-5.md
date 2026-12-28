---
id: TASK-106
title: >-
  Skill project-manager-backlog auf Backlog-CLI 2.0.4 aktualisieren (Workroot
  TASK-5)
status: In Progress
assignee: []
created_date: '2026-12-28T21:39:05Z'
updated_date: '2026-12-28T21:39:10Z'
field_updated_at:
  status: '2026-12-28T21:39:10.520Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 224000
workflow_history:
  - at: '2026-12-28T21:39:06Z'
    status: To Do
  - at: '2026-12-28T21:39:10Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Abgleich des Skills .agents/skills/project-manager-backlog/SKILL.md mit _tpl_Project main ee06eb6 (Commit 1613084 - Backlog-CLI 2.0.4). Template-Datei read-only uebernehmen; Wrapper-Abschnitt scripts/backlog.sh pruefen und erhalten; projektspezifische Zusaetze und skills-lock.json pruefen; CHANGELOG im Abschnitt Unreleased aktualisieren; Gates/PR/CI/Merge/Sync 0 0/Cleanup/Done.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 SKILL.md aus _tpl_Project ee06eb6 read-only uebernommen und Wrapper-Abschnitt scripts/backlog.sh erhalten
- [ ] #2 Projektspezifische Zusaetze und skills-lock.json geprueft und Abweichungen dokumentiert
- [ ] #3 CHANGELOG.md im Abschnitt Unreleased aktualisiert
- [ ] #4 Gates gruen und PR gemergt sowie Sync 0 0 und Worktree/Branch aufgeraeumt und Task Done
<!-- AC:END -->
