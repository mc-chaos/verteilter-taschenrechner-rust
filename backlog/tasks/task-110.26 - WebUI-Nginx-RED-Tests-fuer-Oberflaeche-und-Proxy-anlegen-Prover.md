---
id: TASK-110.26
title: 'WebUI/Nginx: RED-Tests fuer Oberflaeche und Proxy anlegen (Prover)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:59Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.10
  - TASK-110.11
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 254000
workflow_history:
  - at: '2026-12-29T01:23:59Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: prover. Schreibbereich: tests/unit/webui_*.bats (neu) und zugehoerige Testhelfer. Schreibt vor der Implementierung rote Bats-Tests fuer WebUI-Layout; Zustaende; Texte; Barrierefreiheit; Eingabevalidierung (Komma zu Punkt; Bereichs- und Null-Sperre); Trace-Metaelement; responsives Verhalten unter 820 px sowie Nginx-TLS auf 8140; internen Statusport; Proxy-Routen; Allowlist; CSP; Rate-Limits; Header-Durchreichung und OTLP-Pfade. Belegt den roten Lauf im Task. Testart: bats tests/unit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rote Bats-Tests decken WebUI-Layout; Zustaende; Texte; Barrierefreiheit und Eingabevalidierung ab
- [ ] #2 Rote Bats-Tests decken Nginx-Routing; Header; CSP; Rate-Limits; TLS und OTLP-Durchreichung ab
- [ ] #3 Die Tests schlagen vor der Implementierung fehl und das Fehlschlagen ist im Task belegt
<!-- AC:END -->
