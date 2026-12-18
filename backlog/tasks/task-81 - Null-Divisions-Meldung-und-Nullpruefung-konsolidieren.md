---
id: TASK-81
title: Null-Divisions-Meldung und Nullpruefung konsolidieren
status: Done
assignee: []
created_date: '2026-12-17 21:17'
updated_date: '2026-12-18 18:10'
labels: []
dependencies: []
references:
  - crates/calc-core/src
type: enhancement
ordinal: 202000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Eine kanonische Quelle fuer Meldung und Nullpruefung
- [x] #2 frontend und webui duplizieren sie nicht mehr
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-18 18:10
---
Nullpruefung und Null-Divisions-Meldung an einer Stelle in calc-core konsolidiert und in allen Schichten wiederverwendet. Reines Refactoring: Tests vorher/nachher gruen, fmt und clippy -D warnings Exit 0.
---
<!-- COMMENTS:END -->
