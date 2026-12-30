---
id: TASK-110.16
title: 'calc-core: Dezimalkern implementieren (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:14Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.15
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 244000
workflow_history:
  - at: '2026-12-29T01:23:14Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: crates/calc-core/; Cargo.toml; Cargo.lock (Welle-1-Lane fuer das Wurzelmanifest). Implementiert den eigenen Dezimaltyp auf Basis num-bigint mit Mantisse und Skala; 60 signifikante Stellen; ROUND_HALF_UP; Quantisierung auf zehn Nachkommastellen; Festkomma-Formatierung ohne wissenschaftliche Notation; Operandenvalidierung; Grundrechenarten inklusive Null-Division und exakten Fehlertexten; Beruecksichtigung negativer Null. Macht die roten Tests aus TASK-110.15 gruen ohne Testdateien zu aendern. Testart: cargo fmt/clippy/test.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dezimaltyp auf Basis num-bigint mit Mantisse und Skala sowie Praezision 60 und ROUND_HALF_UP und Quantisierung auf zehn Nachkommastellen ist implementiert
- [ ] #2 Validierung; Grundrechenarten; Null-Division und Fehlertexte erfuellen SPECS Abschnitt 2
- [ ] #3 Formatierung ohne wissenschaftliche Notation und negative Null sind korrekt
- [ ] #4 crates/calc-core ist im Workspace eingetragen; Abhaengigkeiten sind gepinnt; fmt; clippy und Tests sind gruen
<!-- AC:END -->
