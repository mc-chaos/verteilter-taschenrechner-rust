---
id: TASK-90
title: WebUI-Kopf zeigt den Projektnamen Rust an
status: To Do
assignee: []
created_date: '2026-12-21T20:28:00Z'
updated_date: '2026-12-26T01:59:05Z'
field_updated_at:
  content: '2026-12-26T01:59:05.139Z'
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

author: validator
created: 2026-12-26T01:52:36Z

---

Test-Gate PASS: bats tests/unit/webui_ui.bats Exit 0 (13/13 ok, inkl. TASK-90 Kopf Rust); git diff --check efc2969..38b23c0 -- services tests Exit 0; Worktree sauber (status --porcelain leer).

---

author: paladin
created: 2026-12-26T01:59:05Z

---

PASS (Review/Devil, paladin) — Änderung minimal (nur index.html:20 "Rust · " ergänzt, Layout unverändert). Test prüft gezielt den <header>-Block (webui_header_text/header_shows_project_name, webui_ui.bats:256-280), Rust als eigenständiges Wort, kein doppelter Text, kein Testbruch. Keine Secrets, keine Risiken.

---
<!-- COMMENTS:END -->
