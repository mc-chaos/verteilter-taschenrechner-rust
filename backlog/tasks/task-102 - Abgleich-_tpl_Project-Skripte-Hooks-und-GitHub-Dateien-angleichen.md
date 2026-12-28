---
id: TASK-102
title: 'Abgleich _tpl_Project: Skripte, Hooks und GitHub-Dateien angleichen'
status: To Do
assignee: []
created_date: '2026-12-28T12:22:47Z'
updated_date: '2026-12-28T12:23:14Z'
field_updated_at:
  content: '2026-12-28T12:23:14.131Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 220000
workflow_history:
  - at: '2026-12-28T12:22:47Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Abgleich mit _tpl_Project (Stand 2026-12-28). Fehlende Skripte: scripts/backlog-hygiene.sh, scripts/check-docs.sh, scripts/skills-review-check.sh, scripts/lib/project-start-checks.sh. Abweichende Skripte: scripts/doctor.sh, scripts/clean-tmp.sh, scripts/normalize-markdown.sh. Hooks vorhanden: autohook, commit-msg/010-conventional-commits, commit-msg/060-role-write-scope, pre-commit/010-quality-checks, pre-commit/020-hygiene, pre-push/010-prevent-main-push, pre-push/020-tag-version-consistency. In Arbeit (TASK-100): pre-commit/010-prevent-main-commit (entspricht dem Template-Hook 090-main-commit-guard, andere Nummer und Name). Es fehlen: pre-commit/030-secret-scan, 040-typos, 050-markdown-links, 060-role-write-scope (als pre-commit, Template-Nummerierung), 070-project-start, 080-backlog-worktree sowie pre-push/040-conventional-commits-range; 010-quality-checks entspricht 010-lint-and-format des Templates. Fehlende Dateien: .github/PULL_REQUEST_TEMPLATE.md, .github/copilot-instructions.md, .cursorrules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Fehlende Skripte uebernommen oder projektspezifisch begruendet ausgelassen
- [ ] #2 Hooks und bats-Tests auf Template-Stand gebracht (Nummerierung, fehlende Hooks, 090 mit E2-Task)
- [ ] #3 .github/PULL_REQUEST_TEMPLATE.md, .github/copilot-instructions.md, .cursorrules ergaenzt
- [ ] #4 Doku (Hook-Tabelle, quality.md) und CHANGELOG aktualisiert, Gates gruen
<!-- AC:END -->
