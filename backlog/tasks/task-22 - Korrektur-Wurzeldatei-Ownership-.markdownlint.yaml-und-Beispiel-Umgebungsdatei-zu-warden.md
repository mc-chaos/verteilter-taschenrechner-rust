---
id: TASK-22
title: >-
  Korrektur Wurzeldatei-Ownership: .markdownlint.yaml und
  Beispiel-Umgebungsdatei zu warden
status: Done
assignee: []
created_date: '2026-12-12 20:55'
updated_date: '2026-12-12 21:07'
labels: []
dependencies: []
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der Mensch hat entschieden: .markdownlint.yaml und *.example-Dateien gehoeren zu warden, nicht zu governance. Bei governance bleibt nur CLAUDE.md; skills-lock.json ist bereits bei warden. Hook, AGENTS.md, docs/workflow.md und CHANGELOG werden korrigiert.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Hook: warden erlaubt .markdownlint.yaml und die Beispiel-Umgebungsdatei; governance nicht mehr.
- [x] #2 AGENTS.md und docs/workflow.md spiegeln die Zuordnung.
- [x] #3 CHANGELOG ist korrigiert.
- [x] #4 bats tests/unit ist gruen.
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-12 21:07
---
Test-Gate PASS auf 5c9e380: bats tests/unit Exit 0 (46/46), shellcheck Exit 0, bash -n Exit 0, yamllint Exit 0; markdownlint genau einmal (warden-Zeile), keine envfile-Variable im Hook. [CLI-Aufruf durch fast-generic]
---

author: judge
created: 2026-12-12 21:07
---
Judge-Gate pass: alle 4 ACs belegt (Hook-Zuordnung, AGENTS.md/docs, CHANGELOG, bats 46/46). [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 21:07
---
Review-Gate pass: governance ohne markdownlint/Umgebungsdatei, warden mit beiden als Literal; Tabellen und CHANGELOG stimmen ueberein. Nicht blockierender Hinweis: .opencode/ bei warden steht nur im Hook, nicht in den Tabellen (vorbestehend). [CLI-Aufruf durch fast-generic]
---

author: chronicler
created: 2026-12-12 21:07
---
Doku: docs/workflow.md Abschnitt 7 und CHANGELOG auf die korrigierte Zuordnung gebracht. [CLI-Aufruf durch fast-generic]
---
<!-- COMMENTS:END -->
