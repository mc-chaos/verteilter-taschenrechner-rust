---
id: TASK-110.27
title: 'WebUI: statische Oberflaeche implementieren (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:24:03Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.26
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 255000
workflow_history:
  - at: '2026-12-29T01:24:03Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: services/webui/ (HTML; CSS; JavaScript). Implementiert die statische Oberflaeche mit zweigeteiltem Layout; Zustaenden; Texten; ARIA/Barrierefreiheit; Eingabevalidierung (Komma zu Punkt; Bereichs- und Null-Sperre); Trace-Metaelement; responsivem Verhalten unter 820 px. Macht die WebUI-Tests aus TASK-110.26 gruen ohne Testdateien zu aendern. Testart: bats tests/unit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Statische Oberflaeche erfuellt Layout; Zustaende; Texte und Barrierefreiheit laut SPECS Abschnitt 8
- [ ] #2 Eingabevalidierung mit Komma-zu-Punkt und Bereichs-/Null-Sperre ist umgesetzt
- [ ] #3 Trace-Metaelement und responsives Verhalten unter 820 px sind umgesetzt
- [ ] #4 WebUI-bats sind gruen
<!-- AC:END -->
