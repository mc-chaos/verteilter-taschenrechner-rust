---
id: TASK-90
title: WebUI-Kopf zeigt den Projektnamen Rust an
status: To Do
assignee: []
created_date: '2026-12-21T20:28:00Z'
updated_date: '2026-12-26T01:45:16Z'
field_updated_at:
  content: '2026-12-26T01:45:16.454Z'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 211000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der WebUI-Kopf zeigt den Projektnamen 'Rust' an. Das Layout bleibt verbindlich; nur der Text wird ergaenzt. Bezug: docs/SPECS.md Abschnitt 8.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 WebUI-Kopf zeigt den Text 'Rust' an
- [ ] #2 Layout der WebUI bleibt gemaess Spezifikation unveraendert
- [ ] #3 Ein UI-Test prueft den Text im Kopf
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: prover
created: 2026-12-26T01:45:16Z

---

Prover RED: Neuer Test 'TASK-90: Kopf der WebUI zeigt den Projektnamen Rust' in tests/unit/webui_ui.bats prueft nur den sichtbaren Text des <header>-Blocks (Tags entfernt, Whitespace eingeebnet, Wortgrenze). bats tests/unit/webui_ui.bats: Exit 1, not ok 12 — 'Projektname Rust fehlt im Kopf (header) der WebUI. Kopftext: ● Dezimalpräzision · verteilt Verteilter Taschenrechner Präzision 10 Nachkommastellen'. Kontrolle (Test 13) gruen: ohne Rust rot, mit Rust (auch in <span>) gruen. Alle 11 Bestandstests gruen. shellcheck: nur vorbestehendes SC2181 auf HEAD-Zeile 133, kein neuer Befund. Commit 7478933 (nur Testdatei). Smith macht gruen, ohne Testdatei zu aendern.

---
<!-- COMMENTS:END -->
