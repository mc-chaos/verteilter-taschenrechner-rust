---
id: TASK-13
title: Dezimaltyp und Grundrechenarten in calc-core
status: In Progress
assignee: []
created_date: '2026-12-12 13:04'
updated_date: '2026-12-12 13:04'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 13000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Eigener Dezimaltyp auf Basis num-bigint haelt Mantisse und Skala
- [ ] #2 Addition Subtraktion Multiplikation und Division rechnen mit 60 signifikanten Stellen
- [ ] #3 Ergebnisse werden auf 10 Nachkommastellen mit ROUND_HALF_UP quantisiert
- [ ] #4 Die Ausgabe ist Festkomma ohne wissenschaftliche Notation und ohne ueberfluessige Endnullen
- [ ] #5 Negative Null wird als 0 ausgegeben
- [ ] #6 Ein roter Test wird vor der Implementierung ausgefuehrt und nachgewiesen
- [ ] #7 scripts/cargo.sh test --workspace ist gruen
<!-- AC:END -->
