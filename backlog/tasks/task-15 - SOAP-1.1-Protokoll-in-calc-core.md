---
id: TASK-15
title: SOAP-1.1-Protokoll in calc-core
status: In Progress
assignee: []
created_date: '2026-12-12 13:04'
updated_date: '2026-12-12 14:01'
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
