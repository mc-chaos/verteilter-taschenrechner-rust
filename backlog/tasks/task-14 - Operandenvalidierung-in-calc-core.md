---
id: TASK-14
title: Operandenvalidierung in calc-core
status: In Progress
assignee: []
created_date: '2026-12-12 13:04'
updated_date: '2026-12-12 13:59'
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

## Comments

<!-- COMMENTS:BEGIN -->
author: skeptic
created: 2026-12-12 13:59
---
Devil-Gate: No-Go mit Auflagen. Auflagen geschlossen: NaN/Inf-Meldung vor Strukturpruefung, skalenabhaengige 1e12-Grenze, -0-Divisor; Zahl-Typ als Entscheidung dokumentiert (JSON-Zahlen werden vor calc-core zu Operand::Text stringifiziert). CLI-Aufruf durch fast-generic.
---

author: validator
created: 2026-12-12 13:59
---
Test-Gate PASS bei 7e077b0: fmt Exit 0; clippy Exit 0 (zusaetzlich frischer Target-Lauf 0 Warnungen); test --workspace Exit 0 (3 passed); test --manifest-path tests/Cargo.toml Exit 0 (24 passed: decimal 8, operand_validation 15, smoke 1). Logs: worktrees/M1/task-14/tmp/. CLI-Aufruf durch fast-generic.
---

author: chronicler
created: 2026-12-12 13:59
---
Doku-Gate: CHANGELOG.md:12 um die Operandenvalidierung ergaenzt. CLI-Aufruf durch fast-generic.
---

author: judge
created: 2026-12-12 13:59
---
Judge-Gate: pass. Alle 9 ACs einzeln belegt (decimal.rs, error.rs, operand.rs, operator.rs; operand_validation.rs; Gate-Logs). CLI-Aufruf durch fast-generic.
---

author: paladin
created: 2026-12-12 13:59
---
Review-Gate: pass. Hinweis 1 (Substring-Fehlklassifikation) wurde behoben und durch einen roten Test belegt (18567a0, 7e077b0); Hinweis 2 (lange Ganzzahlteile) ist durch die 64-KiB-Limits abgedeckt. CLI-Aufruf durch fast-generic.
---
<!-- COMMENTS:END -->
