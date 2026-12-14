---
id: TASK-30
title: '[chore] warden: .github/workflows schreiben duerfen'
status: Done
assignee:
  - warden
created_date: '2026-12-13 22:42'
updated_date: '2026-12-13 22:53'
labels: []
milestone: M9
dependencies: []
references:
  - docs/workflow.md
type: chore
ordinal: 61000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Die Rollentabelle in docs/workflow.md Abschnitt 7 gibt warden .github/workflows/, die Host-Konfiguration in .opencode/oh-my-opencode-slim.json verweigerte es. Diese Task gleicht die Host-Berechtigung an.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 warden darf .github/workflows/** in edit und write schreiben
- [ ] #2 warden darf worktrees/**/.github/workflows/** in edit und write schreiben
- [ ] #3 Die JSON-Konfiguration bleibt gueltig
- [ ] #4 Der Warden-Prompt nennt .github/workflows/ im Schreibbereich
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: warden
created: 2026-12-13 22:53
---
Host-Berechtigung warden/.github/workflows angeglichen; Merge siehe git log.
---
<!-- COMMENTS:END -->
