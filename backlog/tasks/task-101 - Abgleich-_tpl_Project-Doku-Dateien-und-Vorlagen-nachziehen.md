---
id: TASK-101
title: 'Abgleich _tpl_Project: Doku-Dateien und Vorlagen nachziehen'
status: To Do
assignee: []
created_date: '2026-12-28T12:22:46Z'
labels: []
dependencies: []
priority: high
type: docs
ordinal: 219000
workflow_history:
  - at: '2026-12-28T12:22:47Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Abgleich mit _tpl_Project (Stand 2026-12-28). Fehlende Doku-Dateien: docs/agents.md, docs/best-practices-code-dokumentation.md, docs/communication.md, docs/post-finish.md, docs/skills-review.md. Fehlende Vorlagen unter docs/templates/: analyse.md, backlog-config.yml, decision.md, epic.md, frage.md, meilensteine.md, meilenstein.md, planung.md, release.md, spike.md, story.md, task.md, votum.md. Vorlagen uebernehmen und projektspezifisch (Rust) anpassen, in docs/index.md verlinken.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Fehlende Doku-Dateien aus dem Template uebernommen oder begruendet ausgelassen
- [ ] #2 docs/templates um die 13 fehlenden Vorlagen ergaenzt und an Rust angepasst
- [ ] #3 docs/index.md verlinkt alle neuen Dateien; relative Links und Anker gueltig
- [ ] #4 Doku-Gates gruen, CHANGELOG nachgezogen, Aenderung ueber Branch und PR
<!-- AC:END -->
