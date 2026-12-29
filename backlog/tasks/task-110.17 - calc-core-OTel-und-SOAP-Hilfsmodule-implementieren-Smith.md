---
id: TASK-110.17
title: 'calc-core: OTel- und SOAP-Hilfsmodule implementieren (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:19Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.16
references:
  - docs/SPECS.md
  - docs/security.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 245000
workflow_history:
  - at: '2026-12-29T01:23:19Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: crates/calc-core/ (Wurzelmanifest nur falls noetig in dieser Lane). Implementiert OTel-Kontext-; Perzentil- und OTLP-Helfer sowie SOAP-1.1/WSDL-Typen mit einem XML-Parser der DOCTYPE und externe Entitaeten ablehnt. Macht die roten Tests aus TASK-110.15 gruen ohne Testdateien zu aendern. Testart: cargo fmt/clippy/test.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OTel-Kontext; Perzentilberechnung und OTLP-Helfer erfuellen SPECS Abschnitt 7 und sind getestet
- [ ] #2 SOAP-1.1/WSDL-Typen nutzen einen Parser der DOCTYPE und externe Entitaeten ablehnt
- [ ] #3 Keine unsicheren XML-Pfade und Fehler werden gemeldet
- [ ] #4 fmt; clippy und Tests sind gruen
<!-- AC:END -->
