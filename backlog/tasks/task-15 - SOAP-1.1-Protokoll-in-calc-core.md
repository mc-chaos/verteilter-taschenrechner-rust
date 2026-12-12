---
id: TASK-15
title: SOAP-1.1-Protokoll in calc-core
status: In Progress
assignee: []
created_date: '2026-12-12 13:04'
updated_date: '2026-12-12 14:30'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 15000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 SubmitCalculationRequest wird mit quick-xml in den SOAP-1.1-Namespaces geparst
- [ ] #2 DOCTYPE und externe Entitaeten werden abgelehnt
- [ ] #3 Der Request-Body ist auf 64 KiB begrenzt
- [ ] #4 Response und SOAP-Faults werden im spezifizierten Format serialisiert
- [ ] #5 Die WSDL wird mit dem spezifizierten Aufbau erzeugt
- [ ] #6 Strukturfehler liefern die in docs/SPECS.md Abschnitt 4 verifizierten Fault-Texte
- [ ] #7 Ein roter Test wird vor der Implementierung ausgefuehrt und nachgewiesen
- [ ] #8 scripts/cargo.sh test --workspace ist gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: skeptic
created: 2026-12-12 14:29
---
Devil-Gate: No-Go mit Auflagen. Auflagen umgesetzt und durch 8 zusaetzliche Tests abgedeckt (Byte-Grenze 65536/65537, DOCTYPE ohne Entity, numerische/predefinierte Referenzen, Strukturstrenge, BOM, leer/Whitespace, SOAP 1.2). CLI-Aufruf durch fast-generic.
---

author: validator
created: 2026-12-12 14:30
---
Test-Gate PASS bei 5708c89: fmt Exit 0; clippy Exit 0; test --workspace Exit 0 (3 passed); test --manifest-path tests/Cargo.toml Exit 0 (48 passed: decimal 8, operand 15, smoke 1, soap 24). Logs: worktrees/M1/task-15/tmp/testgate-task15-*. CLI-Aufruf durch fast-generic.
---

author: judge
created: 2026-12-12 14:30
---
Judge-Gate: pass. Alle 8 ACs einzeln belegt (soap.rs:9-373; soap_protocol.rs:83-574; Gate-Logs). CLI-Aufruf durch fast-generic.
---

author: paladin
created: 2026-12-12 14:30
---
Review-Gate: pass. XXE/DTD-Abwehr, Entity-Expansion, Groessenlimit, Namespace-Strenge und gepinnte Abhaengigkeiten geprueft; keine ausnutzbaren Befunde. Hinweis current_field.expect (soap.rs:195) ist Defense-in-depth, nicht blockierend. CLI-Aufruf durch fast-generic.
---

author: chronicler
created: 2026-12-12 14:30
---
Doku-Gate: CHANGELOG.md:12 um das SOAP-1.1-Protokoll ergaenzt. CLI-Aufruf durch fast-generic.
---
<!-- COMMENTS:END -->
