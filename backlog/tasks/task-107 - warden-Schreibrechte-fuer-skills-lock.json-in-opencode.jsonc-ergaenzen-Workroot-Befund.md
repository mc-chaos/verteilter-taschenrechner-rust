---
id: TASK-107
title: >-
  warden: Schreibrechte fuer skills-lock.json in opencode.jsonc ergaenzen
  (Workroot-Befund)
status: Done
assignee: []
created_date: '2026-12-28T22:26:24Z'
updated_date: '2026-12-28T22:52:16Z'
field_updated_at:
  status: '2026-12-28T22:52:16.480Z'
  content: '2026-12-28T22:52:14.341Z'
labels: []
dependencies: []
priority: high
type: bug
ordinal: 225000
workflow_history:
  - at: '2026-12-28T22:26:25Z'
    status: To Do
  - at: '2026-12-28T22:26:28Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T22:37:34Z'
    checked: {ac: [1, 2, 3]}
  - at: '2026-12-28T22:52:14Z'
    checked: {ac: [4]}
  - at: '2026-12-28T22:52:16Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Workroot-Befund (msg-20261228T202738.402Z-1068), menschlich freigegeben: Im opencode.jsonc-Permissionsblock von warden fehlen Allows, obwohl skills-lock.json laut Rollentabelle (AGENTS.md, Hook 060-role-write-scope) zum warden-Scope gehoert. Vier Allow-Regeln edit/write fuer skills-lock.json und worktrees/**/skills-lock.json vor den abschliessenden _tpl_Project-Denies ergaenzen; alle anderen Rollen und Regeln unveraendert; keine weiteren Berechtigungsaenderungen; Reload-Gate beachten.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 warden hat in opencode.jsonc edit- und write-Allow fuer skills-lock.json und worktrees/**/skills-lock.json
- [x] #2 Alle anderen Rollen und Regeln in opencode.jsonc bleiben unveraendert
- [x] #3 Red-Green-Test in tests/unit/warden_scope.bats belegt die neuen Allows
- [x] #4 Doku und CHANGELOG aktualisiert und Gates gruen sowie PR gemergt und Task Done
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-28T22:32:52Z

---

Test-Gate PASS 634fa4b: Rollen-Hoheit 1aee0db..634fa4b ok (backlog: backlog/, prover: tests/, warden: opencode.jsonc, governance: CHANGELOG.md+docs/, Trailer Role/Task gesetzt). opencode.jsonc: genau 4 neue Allows (edit/write fuer skills-lock.json und worktrees/**/skills-lock.json), im warden-Block vor den _tpl_Project-Denies, keine anderen Rollen/Regeln geaendert, kein apply_patch fuer skills-lock.json, JSONC gueltig. Checks Exit 0: bats tests/unit/warden_scope.bats 25/25, bats tests/unit 250/250, scripts/check-docs.sh --strict, scripts/check-markdownlint.sh (0 Befunde), scripts/check-relative-links.py (496 Links, 0 gebrochen), git diff --check 1aee0db..634fa4b leer, scripts/doctor.sh gesund. Keine Secrets im Diff.

---

author: paladin
created: 2026-12-28T22:33:45Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat) Review-Votum TASK-107 - PASS. Merge-Freigabe: ja.

Zusammenfassung: Diff 1aee0db..634fa4b enthaelt genau die vier erwarteten edit/write-Allow-Regeln fuer skills-lock.json und worktrees/**/skills-lock.json im warden-Block von opencode.jsonc, korrekt vor den abschliessenden _tpl_Project-Regeln platziert. Keine anderen Rollen/Regeln geaendert. Tests/Doku/CHANGELOG konsistent. Keine Secrets.

Pruefpunkte:
1. opencode.jsonc (1485665, +4): Zeilen 561 edit skills-lock.json allow, 562 edit worktrees/**/skills-lock.json allow, 606 write skills-lock.json allow, 607 write worktrees/**/skills-lock.json allow; nach den .cursorrules-Allows (559-560/604-605) und vor .githooks/** (563/608); vor den letzten vier _tpl_Project-Regeln (693-696). Kein apply_patch fuer skills-lock.json (bleibt ueber apply_patch * deny gesperrt). Vergleich gegen Haupt-Checkout main (Basis 1aee0db): dort fehlen genau diese vier Zeilen, sonst warden-Block identisch; andere Agenten unabhaengig. JSONC gueltig.
2. AGENTS.md Rollentabelle Z. 151 und docs/workflow.md Abschnitt 7 Z. 163 nennen skills-lock.json im warden-Scope (unveraendert). Hook 060-role-write-scope Z. 101: skills-lock.json exakt im warden-role_paths; keine Ausweitung. Reload-Gate dokumentiert (CHANGELOG 254-255, docs/workflow.md 208-209, docs/lsp.md 107-109); docs/lsp.md praezisiert: LSP-Einstellungen ohne Neustart, Host-Berechtigungen erst nach Host-Reload.
3. Tests tests/unit/warden_scope.bats (e2c6fd4, +116): nicht-vakuum - assert_effective warden edit/write allow auf Root+Worktree; assert_entry prueft die vier exakten action+resource-Eintraege; skills_lock_order_check erzwingt allow-Effect und Position vor _tpl_Project; Regression orchestrator/smith effektiv deny. RED belegt durch Commit-Reihenfolge (Test vor Implementierung); gegen Basis fehlen die Eintraege real.
4. Doku/CHANGELOG: CHANGELOG.md [Unreleased] -> Changed (252-255) mit Reload-Hinweis und TASK-107; docs/workflow.md Abschnitt 7 (206-209); docs/lsp.md (107-109); keine Widersprueche, keine schaedliche Dopplung.
5. Sicherheit: keine Secrets in geaenderten Dateien; Berechtigung nur fuer eigene Projektdatei skills-lock.json (warden-Scope), keine Ausweitung; worktrees/**/skills-lock.json konsistent mit .cursorrules-Muster. Hinweis (kein Befund): warden besitzt ohnehin shell/bash * allow; die Regeln stellen deklarative Konsistenz zur Rollentabelle her; Durchsetzung bleibt bei Hook + Test-Gate.

Must-Fix: keine. Nice-to-have (kein Merge-Blocker): assert_entry zaehlt nicht exakt vier skills-lock-Eintraege (effektive + Order-Tests decken Korrektheit ab); Reload-Hinweis steht dreifach in eigenem Kontext (vertretbar).

Merge-Freigabe: ja.

---

author: chronicler
created: 2026-12-28T22:34:16Z

---

(eingetragen durch fast-generic, da chronicler kein Shell/backlog hat) Doku-Gate TASK-107: PASS.

CHANGELOG.md fuehrt den deutschsprachigen TASK-107-Eintrag unter [Unreleased] -> Changed, vor TASK-106; Rechte, betroffene Pfade und Reload-Hinweis entsprechen dem beschriebenen Umfang. docs/workflow.md Abschnitt 7 nennt die vier edit-/write-Freigaben fuer skills-lock.json und worktrees/**/skills-lock.json sowie ihre Position vor den abschliessenden _tpl_Project-Regeln; stimmt mit den vier Eintraegen in opencode.jsonc und dem warden-Scope in AGENTS.md ueberein. docs/lsp.md unterscheidet den Reload fuer Host-Berechtigungen von Aenderungen an LSP-Einstellungen und nennt opencode reload. README.md, docs/quality.md und docs/security.md ohne widerspruechliche Aussagen zu warden-Berechtigungen; gepruefte Erwaehnungen in docs/tools.md, docs/PROJECT.md und docs/suggested_skills.md konsistent. Verweise/Anker plausibel; kein Doku-Doppeleintrag oder unbelegter Zusatzbefund. Der tatsaechliche Host-Reload wurde im Rahmen dieser reinen Dokumentationspruefung nicht ausgefuehrt.

---

author: judge
created: 2026-12-28T22:37:00Z

---

Judge-Votum TASK-107 — fail-mit-Auflagen (Freigabe fuer AC #1–#3; AC #4 Integration noch offen).

Basis/HEAD: 1aee0db..634fa4b; Commits 77fdf4e (backlog), e2c6fd4 (prover RED-Test), 1485665 (warden opencode.jsonc), 634fa4b (governance Doku).

AC #1 — PASS. warden edit/write-Allow fuer skills-lock.json und worktrees/**/skills-lock.json: opencode.jsonc Z. 561 (edit skills-lock.json), 562 (edit worktrees/**/skills-lock.json), 606 (write skills-lock.json), 607 (write worktrees/**/skills-lock.json), je effect allow. git diff --numstat = 4/0.

AC #2 — PASS. Keine anderen Rollen/Regeln geaendert: opencode.jsonc-Diff exakt 4 insertions/0 deletions; Basis 1aee0db hat 0 skills-lock-Eintraege, HEAD 4. Position vor _tpl_Project durch skills_lock_order_check + tpl_tail_check erzwungen.

AC #3 — PASS. tests/unit/warden_scope.bats (e2c6fd4, +116) liegt vor Implementierung (1485665) → RED belegt. Fuenf TASK-107-Tests (edit/write effektiv allow, vier exakte Eintraege, orchestrator/smith deny, Reihenfolge). Validator: warden_scope 25/25, bats 250/250.

AC #4 — TEILWEISE. Doku/CHANGELOG gruen (CHANGELOG 252-255, workflow 206-209, lsp 107-109, Reload-Hinweis); Test/Review/Doku-Gate gruen. Offen: PR gemergt + Task Done (Status In Progress), Push/PR/CI/Merge/Sync/Cleanup, Reload-Gate (Host-Reload nicht ausgefuehrt).

Auflagen (einzeln pruefbar):
1. Task-Datei committen (Role: backlog) inkl. aller Gate-Kommentare und abgehakte AC #1–#3.
2. Feature-Branch pushen, PR gegen main, CI gruen.
3. Merge --no-ff mit Role-/Task-Trailer.
4. Sync: git rev-list --left-right --count origin/main...main = 0<TAB>0.
5. Cleanup: Branch und Worktree entfernen.
6. AC #4 abhaken, Task Done, Integrationsbeleg (Merge-SHA, PR-Nummer, Sync 0 0) vermerken.
7. Reload-Gate: Host-Reload durchfuehren/dokumentieren (sonst nur deklarative Aenderung).

---

author: orchestrator
created: 2026-12-28T22:52:14Z

---

Integrationsbeleg (Orchestrator, gemaess Judge-Auflage): PR #57 gemergt (https://github.com/mc-chaos/verteilter-taschenrechner-rust/pull/57), Merge-Commit f944e86 (2026-12-28T22:51:31Z); CI 18/19 pass (1 Robot-Auth-Fail bekannter Redis-Stream-502-Flake, nicht required); 0 offene Review-Threads; main sync 0 0; Worktree/Branch M13/task-107-warden-skills-lock-allows aufgeraeumt; AC #1-#3 im Feature-Branch abgehakt und gemergt; AC #4 erfuellt (Gates gruen, PR gemergt, Sync 0 0, Cleanup). Reload-Gate: opencode.jsonc-Aenderung (warden edit/write skills-lock.json + worktrees/**/skills-lock.json) wirkt erst nach Host-Reload der OpenCode-Session; Host-Reload ist Host-/Mensch-Schritt und noch ausstehend (keine Laufzeitaussage vorher).

---
<!-- COMMENTS:END -->
