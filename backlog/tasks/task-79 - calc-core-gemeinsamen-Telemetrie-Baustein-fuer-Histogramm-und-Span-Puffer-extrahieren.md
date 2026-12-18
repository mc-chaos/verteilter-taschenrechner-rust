---
id: TASK-79
title: >-
  calc-core: gemeinsamen Telemetrie-Baustein fuer Histogramm und Span-Puffer
  extrahieren
status: Done
assignee: []
created_date: '2026-12-17 21:17'
updated_date: '2026-12-18 17:49'
labels: []
dependencies: []
references:
  - crates/calc-core/src
type: enhancement
ordinal: 200000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Frontend und Backend nutzen denselben kleinen Baustein
- [x] #2 Metriknamen und Attribute bleiben unveraendert
- [ ] #3 Bestehende Tests bleiben gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-18 17:49
---
Gemeinsamen Telemetrie-Baustein fuer Histogramm und Span-Puffer extrahiert (reines Refactoring, oeffentliche API unveraendert). Nachweis: cargo test -p calc-core vorher/nachher gruen, fmt und clippy -D warnings Exit 0.
---
<!-- COMMENTS:END -->
