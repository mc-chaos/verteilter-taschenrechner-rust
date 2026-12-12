---
id: TASK-20
title: Warden-Schreibhoheit für .github/workflows erweitern
status: Done
assignee: []
created_date: '2026-12-12 18:22'
updated_date: '2026-12-12 18:31'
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
- [x] #1 Der Hook 060-role-write-scope erlaubt der Rolle warden Commits unter .github/workflows/.
- [x] #2 AGENTS.md Abschnitt 0 nennt .github/workflows/ im Schreibbereich von warden.
- [x] #3 shellcheck und bash -n über den Hook sind grün; bats tests/unit ist grün.
- [x] #4 Kein anderer Rollenpfad ist verändert.
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-12 18:31
---
Test-Gate PASS auf e98862e: shellcheck Exit 0, bash -n Exit 0, bats tests/unit Exit 0 (15/15 ok). Arbeitsbaum vor/nach sauber, HEAD unverändert. [CLI-Aufruf durch fast-generic]
---

author: judge
created: 2026-12-12 18:31
---
Judge-Gate pass: alle 4 ACs belegt (Hook-Commit e98862e, AGENTS.md-Commit 217a46f auf main, Tests grün, keine anderen Rollenpfade geändert). [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 18:31
---
Devil-Gate pass: Präfixform korrekt (nur .github/workflows/<datei>), keine Überbreite gegenüber bestehender Rechteklasse warden, keine Kollision mit anderen Rollen. [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 18:31
---
Review-Gate pass: Pfadliste korrekt und stilkonform, keine Regression, keine Secrets. Auflagen erledigt: docs/workflow.md nachgezogen, AGENTS.md nach Merge konsistent. Empfehlung: künftiger bats-Regressionstest für den Hook. [CLI-Aufruf durch fast-generic]
---

author: chronicler
created: 2026-12-12 18:31
---
Doku-Gate: docs/workflow.md an AGENTS.md angeglichen, CHANGELOG.md um Changed-Eintrag ergänzt. [CLI-Aufruf durch fast-generic]
---
<!-- COMMENTS:END -->
