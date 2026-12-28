---
id: TASK-107
title: >-
  warden: Schreibrechte fuer skills-lock.json in opencode.jsonc ergaenzen
  (Workroot-Befund)
status: In Progress
assignee: []
created_date: '2026-12-28T22:26:24Z'
updated_date: '2026-12-28T22:26:28Z'
field_updated_at:
  status: '2026-12-28T22:26:28.431Z'
labels: []
dependencies: []
priority: high
type: bug
ordinal: 225000
workflow_history:
  - at: '2026-12-28T22:26:25Z'
    status: To Do
  - at: '2026-12-28T22:26:28Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Workroot-Befund (msg-20261228T202738.402Z-1068), menschlich freigegeben: Im opencode.jsonc-Permissionsblock von warden fehlen Allows, obwohl skills-lock.json laut Rollentabelle (AGENTS.md, Hook 060-role-write-scope) zum warden-Scope gehoert. Vier Allow-Regeln edit/write fuer skills-lock.json und worktrees/**/skills-lock.json vor den abschliessenden _tpl_Project-Denies ergaenzen; alle anderen Rollen und Regeln unveraendert; keine weiteren Berechtigungsaenderungen; Reload-Gate beachten.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 warden hat in opencode.jsonc edit- und write-Allow fuer skills-lock.json und worktrees/**/skills-lock.json
- [ ] #2 Alle anderen Rollen und Regeln in opencode.jsonc bleiben unveraendert
- [ ] #3 Red-Green-Test in tests/unit/warden_scope.bats belegt die neuen Allows
- [ ] #4 Doku und CHANGELOG aktualisiert und Gates gruen sowie PR gemergt und Task Done
<!-- AC:END -->
