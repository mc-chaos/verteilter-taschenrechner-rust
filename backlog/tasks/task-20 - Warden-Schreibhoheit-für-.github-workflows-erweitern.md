---
id: TASK-20
title: Warden-Schreibhoheit für .github/workflows erweitern
status: To Do
assignee: []
created_date: '2026-12-12 18:22'
labels: []
dependencies: []
type: chore
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Die Schreibhoheit der Rolle warden wird um .github/workflows/ erweitert, damit CI-Workflow-Dateien künftig von warden gepflegt werden können. Betroffen: .githooks/hooks/commit-msg/060-role-write-scope (Pfadliste der Rolle warden) und AGENTS.md Abschnitt 0 (Rollentabelle). Menschliche Freigabe liegt vor.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Der Hook 060-role-write-scope erlaubt der Rolle warden Commits unter .github/workflows/.
- [ ] #2 AGENTS.md Abschnitt 0 nennt .github/workflows/ im Schreibbereich von warden.
- [ ] #3 shellcheck und bash -n über den Hook sind grün; bats tests/unit ist grün.
- [ ] #4 Kein anderer Rollenpfad ist verändert.
<!-- AC:END -->
