---
id: TASK-13
title: Dezimaltyp und Grundrechenarten in calc-core
status: In Progress
assignee: []
created_date: '2026-12-12 13:04'
updated_date: '2026-12-12 13:31'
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

## Comments

<!-- COMMENTS:BEGIN -->
author: skeptic
created: 2026-12-12 13:31
---
Devil-Gate: Go mit Auflagen (einmalige Rundung an der 11. Nachkommastelle, vorzeichenbewusstes HALF_UP, keine e-Notation). Umgesetzt und durch Guard-Tests belegt. Ein Erwartungswert (999999999999.9999999999/0.0000000001) war mathematisch falsch; korrekt ist 9999999999999999999999. CLI-Aufruf durch fast-generic.
---

author: validator
created: 2026-12-12 13:31
---
Test-Gate PASS bei 60fc949: fmt Exit 0; clippy Exit 0; test --workspace Exit 0 (3 passed guard_cases); test --manifest-path tests/Cargo.toml Exit 0 (decimal_arithmetic 8 passed, smoke 1 passed, 0 failed). Logs: worktrees/M1/task-13/tmp/testgate-task13-*/. CLI-Aufruf durch fast-generic.
---

author: judge
created: 2026-12-12 13:31
---
Judge-Gate: pass. Alle 7 ACs einzeln belegt (decimal.rs:19-230; tests/tests/decimal_arithmetic.rs:28-129; guard_cases.rs:18-56; Gate-Logs). CLI-Aufruf durch fast-generic.
---

author: paladin
created: 2026-12-12 13:31
---
Review-Gate: pass. Arithmetik, Rundung und Formatierung spec-konform; gepinnte Abhaengigkeiten; keine Scope-Verletzung. Hinweis: parse validiert Bereich/Nachkommastellen noch nicht (TASK-14). CLI-Aufruf durch fast-generic.
---

author: chronicler
created: 2026-12-12 13:31
---
Doku-Gate: CHANGELOG.md:12 um den calc-core-Dezimaltyp ergaenzt. CLI-Aufruf durch fast-generic.
---
<!-- COMMENTS:END -->
