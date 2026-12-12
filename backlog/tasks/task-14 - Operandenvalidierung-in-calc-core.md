---
id: TASK-14
title: Operandenvalidierung in calc-core
status: In Progress
assignee: []
created_date: '2026-12-12 13:04'
updated_date: '2026-12-12 13:33'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 14000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Boolesche Operanden werden mit der Meldung Boolesche Werte sind als Operanden nicht erlaubt. abgelehnt
- [ ] #2 Nicht numerische Strings werden mit Der Operand ist keine gueltige Dezimalzahl. abgelehnt
- [ ] #3 Nicht endliche Werte werden mit Nur endliche Dezimalzahlen sind erlaubt (kein NaN oder Infinity). abgelehnt
- [ ] #4 Mehr als zehn Nachkommastellen werden mit Maximal 10 Nachkommastellen sind erlaubt. abgelehnt
- [ ] #5 Betraege groesser als 1e12 werden mit Der Betrag darf 1e12 nicht ueberschreiten. abgelehnt
- [ ] #6 Division durch Null wird mit Null ist als Divisor nicht erlaubt. abgelehnt
- [ ] #7 Ungueltige Operatoren werden abgelehnt
- [ ] #8 Ein roter Test wird vor der Implementierung ausgefuehrt und nachgewiesen
- [ ] #9 scripts/cargo.sh test --workspace ist gruen
<!-- AC:END -->
