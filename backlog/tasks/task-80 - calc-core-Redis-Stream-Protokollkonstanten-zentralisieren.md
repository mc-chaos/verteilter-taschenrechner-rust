---
id: TASK-80
title: 'calc-core: Redis-Stream-Protokollkonstanten zentralisieren'
status: Done
assignee: []
created_date: '2026-12-17 21:17'
updated_date: '2026-12-18 18:07'
labels: []
dependencies: []
references:
  - crates/calc-core/src
type: enhancement
ordinal: 201000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Key-Praefix und Feldnamen sind an einer Stelle definiert
- [x] #2 Producer und Consumer nutzen die Konstanten
- [ ] #3 Der Vertrag in SPECS Abschnitt 5 bleibt unveraendert
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-18 18:07
---
Redis-Stream-Protokollkonstanten (Stream-Namen, Feldnamen, Status-/error_code-Werte, MAXLEN, TTL, XREAD) in calc-core zentralisiert und in Backend und Frontend wiederverwendet; keine duplizierten String-Literale mehr. Reines Refactoring: Tests vorher/nachher gruen, fmt und clippy -D warnings Exit 0.
---
<!-- COMMENTS:END -->
