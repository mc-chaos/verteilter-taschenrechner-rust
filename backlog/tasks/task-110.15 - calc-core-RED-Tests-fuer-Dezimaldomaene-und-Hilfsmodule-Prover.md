---
id: TASK-110.15
title: 'calc-core: RED-Tests fuer Dezimaldomaene und Hilfsmodule (Prover)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:08Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.10
  - TASK-110.11
references:
  - docs/SPECS.md
  - docs/testing.md
documentation:
  - docs/SPECS.md
  - docs/testing.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 243000
workflow_history:
  - at: '2026-12-29T01:23:09Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: prover. Schreibbereich: tests/ ohne Manifeste (tests/tests/). Schreibt vor der Implementierung rote Tests fuer den Zahlenvertrag (Bereich -1e12 bis 1e12; maximal zehn Nachkommastellen; 60 signifikante Stellen; ROUND_HALF_UP; negative Null; Fehlertexte laut SPECS Abschnitt 2); Operatoren; Formatierung ohne wissenschaftliche Notation; SOAP-1.1/WSDL-Typen mit Parser der DOCTYPE und externe Entitaeten ablehnt; OTel-Kontext; Perzentil- und OTLP-Helfer. Belegt den roten Lauf im Task. Testart: cargo test --manifest-path tests/Cargo.toml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rote Tests decken Zahlenvertrag; Operandenvalidierung; Operatoren; Rundung; Formatierung und Fehlertexte aus SPECS Abschnitt 2 ab
- [ ] #2 Rote Tests decken SOAP-1.1/WSDL-Typen mit ablehnendem DOCTYPE- und Entity-Schutz ab
- [ ] #3 Rote Tests decken OTel-; Perzentil- und OTLP-Helfer ab
- [ ] #4 Die Tests schlagen vor der Implementierung fehl und das Fehlschlagen ist im Task belegt
<!-- AC:END -->
