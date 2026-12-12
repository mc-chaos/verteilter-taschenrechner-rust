---
id: TASK-21
title: 'Korrektur Wurzeldatei-Ownership: skills-lock.json gehoert zu warden'
status: Done
assignee: []
created_date: '2026-12-12 20:48'
updated_date: '2026-12-12 20:52'
labels: []
dependencies: []
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Die Lane M1/task-2 hat vier Wurzeldateien der Rolle governance zugeordnet. Der Mensch hat entschieden: skills-lock.json gehoert stattdessen zu warden (der Rest bleibt governance). Hook, AGENTS.md, docs/workflow.md und CHANGELOG werden korrigiert.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Der Hook erlaubt skills-lock.json nur fuer warden, nicht fuer governance.
- [x] #2 AGENTS.md und docs/workflow.md spiegeln die Zuordnung.
- [x] #3 CHANGELOG ist korrigiert.
- [x] #4 bats tests/unit ist gruen.
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-12 20:52
---
Test-Gate PASS auf c33e2ad: bats tests/unit Exit 0 (46/46), shellcheck Exit 0, bash -n Exit 0, yamllint Exit 0; skills-lock.json genau einmal im Hook, in der warden-Zeile. [CLI-Aufruf durch fast-generic]
---

author: judge
created: 2026-12-12 20:52
---
Judge-Gate pass: alle 4 ACs belegt (Hook-Zuordnung, AGENTS.md/docs, CHANGELOG, bats gruen). [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 20:52
---
Review-Gate pass: Hook erlaubt skills-lock.json nur warden; AGENTS.md, docs/workflow.md und CHANGELOG stimmen ueberein, kein Doppeleintrag. [CLI-Aufruf durch fast-generic]
---

author: chronicler
created: 2026-12-12 20:52
---
Doku: docs/workflow.md Abschnitt 7 und CHANGELOG auf die korrigierte Zuordnung gebracht. [CLI-Aufruf durch fast-generic]
---
<!-- COMMENTS:END -->
