---
id: TASK-97
title: 'OMO-Plugin 3.0.11: Permission-Bloecke nach opencode.jsonc migrieren'
status: Done
assignee: []
created_date: '2026-12-27T11:32:44Z'
updated_date: '2026-12-27T12:27:22Z'
field_updated_at:
  content: '2026-12-27T12:27:22.678Z'
  status: '2026-12-27T12:27:22.678Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 218000
workflow_history:
  - at: '2026-12-27T11:32:44Z'
    status: To Do
  - at: '2026-12-27T12:27:22Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Auftrag des Workroot vom 2026-12-27 (ausdrueckliche Freigabe durch den Menschen erteilt): Der Workroot aktualisiert oh-my-opencode-slim von 3.0.9 auf 3.0.11; ab 3.0.10 lehnt Slim pro-Agent-Permissions in .opencode/oh-my-opencode-slim.json beim Start ab (agents.judge.permission was removed. Use native agents.<id>.permissions in opencode.json[c]). Migration 1:1 ohne Ausweitung/Lockerung: Baseline der effektiven permissions-Arrays per opencode debug agents sichern, in opencode.jsonc agents.<id>.permissions exakt eintragen, altes agent-Objekt (agent.orchestrator.permission) entfernen, in .opencode/oh-my-opencode-slim.json nur den Schluessel permission bei den betroffenen Agenten entfernen, Tests/Regeln/Doku anpassen und Gleichheit der effektiven permissions pruefen (Plugin weiter 3.0.9).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Baseline vor der Aenderung gesichert: opencode debug agents, effektive permissions-Arrays fuer alle Agenten mit permission-Block in .opencode/oh-my-opencode-slim.json
- [x] #2 opencode.jsonc enthaelt fuer die 8 Agenten agents.<id>.permissions exakt das gesicherte Baseline-Array (Reihenfolge unveraendert); altes agent-Objekt entfernt; JSONC gueltig
- [x] #3 .opencode/oh-my-opencode-slim.json entfernt bei den 8 Agenten nur den Schluessel permission; skills, mcps, Modelle, Beschreibungen usw. unveraendert
- [x] #4 Tests/Regeln/Doku/Hooks angepasst: bats-Tests pruefen die neuen Permission-Arrays in opencode.jsonc; AGENTS.md/docs/workflow.md/CHANGELOG beschreiben den Ist-Zustand
- [x] #5 Gleichheitspruefung: opencode debug agents nach der Aenderung liefert fuer alle 8 Agenten identische effektive permissions-Arrays wie die Baseline; alle lokalen Gates gruen
- [x] #6 Branch gemergt, Worktree/Branch aufgeraeumt, main sauber; Rueckmeldung an opencode-slim-test per Agent-Bus
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-27T12:17:04Z

---

Test-Gate PASS (validator, Worktree M13/task-97-omo-permissions, HEAD 2dc5ca5, Basis 599742a).

Pflichtpruefungen (Logs /tmp/opencode/task97-validator-*.log):
- scripts/cargo.sh fmt --all -- --check: Exit 0
- scripts/cargo.sh clippy --workspace --all-targets -- -D warnings: Exit 0 im Wiederholungslauf; initialer Lauf Exit 101 durch parallelen Container-Mount waehrend scripts/doctor.sh ('failed to open /workdir/Cargo.lock Permission denied'), danach sequentiell gruen (Logs task97-validator-clippy-initial.log und task97-validator-clippy-retry.log)
- scripts/cargo.sh test --workspace: Exit 0 (11 Suites, 52 passed, 0 failed, 0 ignored)
- scripts/cargo.sh test --manifest-path tests/Cargo.toml: Exit 0 (21 Suites, 213 passed, 0 failed, 1 ignored)
- shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/*: Exit 0
- yamllint .: Exit 0
- scripts/doctor.sh: Exit 0 (Projektbasis ist gesund)
- markdownlint AGENTS.md README.md CHANGELOG.md docs: Exit 0
- python3 scripts/check-relative-links.py: Exit 0 (383 Links, 0 gebrochen)
- bats tests/unit: Exit 0 (187 ok, 0 not ok, 1 vorbestehender Skip M6-T7 DB-Image); 31/31 TASK-97-Tests gruen: orchestrator_permissions 10, smith_proto_scope 14, omo_native_permissions 7.

Migrationsnachweise:
- Statisch: opencode.jsonc gueltiges JSONC; top-level agent fehlt, uebrige top-level Keys unveraendert; agents enthaelt die 8 Agenten; agents.<id>.permissions exakt gleich Baseline-Array (Elemente inkl. Reihenfolge/Duplikate) 8/8 (Laengen judge 62, orchestrator 102, smith 150, prover 94, warden 168, chronicler 128, documenter 106, fast-generic 77). .opencode/oh-my-opencode-slim.json gueltiges JSON, 8 Agenten ohne permission-Key, presets/preset/skills_add/prompt erhalten; alte Config ohne permission-Keys == neue Config (nur permission-Entfernungen).
- Dynamisch isoliert (/tmp/opencode/iso-omo-validator): opencode debug agents --standalone Exit 0, stderr leer, 8 Agenten vorhanden (21 inkl. eingebauter); omo-perm-check.py Exit 0, alle 8 OK, Block=True, Entscheidungs-Diffs=0; Tail-Check PASS (tail_len=2 je Agent, exakte Wiederholung des Baseline-Endes, 0 Abweichungen).
- Rollen-Hoheit 599742a..HEAD: 41334d8/4e50382 prover (tests/unit), a2100c3 warden (opencode.jsonc, .opencode/oh-my-opencode-slim.json), 15b49ed governance (CHANGELOG.md, docs/workflow.md), 2dc5ca5 orchestrator (AGENTS.md); alle mit Role/Task: TASK-97, keine fremden Dateien, 0 Secret-Treffer im Diff.

Hinweis: Die Task-Datei ist untracked und wurde nicht committed; dieser Kommentar ist die einzige Aenderung durch den Validator.

Votum: PASS.

---

author: validator
created: 2026-12-27T12:22:36Z

---

Test-Gate-Nachtrag PASS zu HEAD bbd3473 (validator, Branch M13/task-97-omo-permissions).

Aenderung seit meinem PASS (2dc5ca5): nur Commit bbd3473 (Role prover, Task: TASK-97) mit tests/unit/omo_native_permissions.bats +96 Zeilen (4 neue Last-Match-Tests: native_effective/assert_effective mit fnmatch, Default deny, Gegenproben fuer chronicler/documenter/fast-generic; nicht vakuum, kein opencode-Binary noetig). Rollen-Schreibhoheit ok, keine fremden Dateien, keine Secret-Muster.
Configs/Doku/AGENTS unveraendert: git diff a2100c3..HEAD -- opencode.jsonc .opencode/oh-my-opencode-slim.json ist leer; stichprobenartige Baseline-Gleichheit (chronicler, documenter, fast-generic, warden) weiter True, top-level agent fehlt; der vorherige statische 8/8-Vergleich und der isolierte Lauf gelten fort.
bats tests/unit: Exit 0, 191 ok, 0 not ok, 1 vorbestehender Skip (M6-T7 DB-Image); TASK-97-Tests jetzt 35/35 gruen (orchestrator_permissions 10, smith_proto_scope 14, omo_native_permissions 11). Logs: /tmp/opencode/task97-validator-recheck-bats.log, /tmp/opencode/task97-validator-recheck-static.log.
Vorheriges Test-Gate-PASS gilt fort.

Votum: PASS.

---

author: paladin
created: 2026-12-27T12:23:14Z

---

Paladin-Review-Votum TASK-97 (HEAD bbd3473, Basis 599742a): PASS — kein Must-Fix, Merge-Freigabe ja (vorbehaltlich gruener Gates).

Statische Pruefung: `opencode.jsonc` top-level `agents` mit exakt 8 Agenten (judge 73, orchestrator 139, smith 245, prover 399, warden 497, chronicler 669, documenter 801, fast-generic 911), nicht-leere `permissions`-Arrays aus {action, resource, effect}; kein top-level `agent`; lsp/mcp unveraendert; `.opencode/oh-my-opencode-slim.json` ohne `permission`-Treffer, uebrige Keys (description/skills/skills_add/prompt/presets) erhalten; chronicler/documenter/fast-generic jetzt leere Agent-Objekte (ihr einziger Inhalt war permission). Rollen-Konsistenz Last-Match nachgezogen: orchestrator edit AGENTS.md+Codemap, write/apply_patch nur AGENTS.md+.bus, shell nur backlog */*backlog.sh*/git log*/*codemap.mjs*; smith src/crates/proto/services/*/Manifeste; prover tests/**; warden Infra/Config/opencode.jsonc/.opencode/**; chronicler/documenter docs/**+README/CHANGELOG/SECURITY/CLAUDE/.agents; fast-generic shell/bash allow — deckungsgleich mit AGENTS.md §0 und docs/workflow.md §7, keine Ausweitung. Tests nicht-vakuum, ohne opencode-Binary.

Should-Fix 1 (Last-Match-Testluecke fuer die fruehen `* | allow`-Eintraege bei chronicler/documenter/fast-generic) ist mit Commit bbd3473 (`tests/unit/omo_native_permissions.bats` +96) GESCHLOSSEN: Helper native_effective (fnmatch action+resource, Last-Match-Wins, Default deny, Exit 3 wenn nicht migriert), assert_effective; Tests pinnen chronicler/documenter edit/write/apply_patch auf src/main.rs = deny und shell/bash (rm -rf src, echo hi) = deny; fast-generic edit/write/apply_patch src/main.rs = deny; Gegenproben fast-generic bash/shell echo hi = allow und chronicler/documenter edit/write docs/guide.md = allow (nicht vakuum). Erwartungen gegen opencode.jsonc verifiziert (chronicler shell/bash 777/778 deny, edit 738 deny / docs 739 allow; documenter edit docs 855 allow; fast-generic bash/shell 967/966 allow). Keine Regression (nur additive Tests).

Nits: 3.0.10 = Version ab der permission-Bloecke abgelehnt werden, 3.0.11 = Zielversion des zentralen Plugin-Upgrades -> kein Widerspruch; Doku-Angleichung write/apply_patch-Codemap an 12:27-Baseline durch Test-Gate belegt; optionaler Nit (Golden-File/Block+Tail-Test) offen. Exakte 1:1-Gleichheit zur Baseline, bats, markdownlint und Linkcheck wurden nicht von paladin selbst ausgefuehrt (kein Shell/external_directory); dafuer Validator-Test-Gate PASS (8/8 exakt, isolierter Lauf Block=True/Diffs=0/Tail harmlos, bats 191 ok, 35/35 TASK-97) und fast-generic-Lint (markdownlint Exit 0, Linkcheck Exit 0, 383 Links).

Hinweis: fast-generic fuehrt den backlog-Aufruf fuer paladin aus (paladin hat kein Shell/external_directory).

---

author: chronicler
created: 2026-12-27T12:23:43Z

---

Votum: PASS (Dokumentation) — governance/chronicler.

`docs/workflow.md` (Abschnitt 7, Zeilen 144–165) und `CHANGELOG.md` (Unreleased → Changed, Zeilen 236–244) dokumentieren die Migration.

Abgleich mit dem Ist-Zustand: Die acht Agenten verwenden native `agents.<id>.permissions`-Listen in `opencode.jsonc`; die alten `permission`-Blöcke fehlen in `.opencode/oh-my-opencode-slim.json`. Inhalt und Reihenfolge der Listen wurden 1:1 übernommen.

Prüfungen: Markdownlint Exit 0; Relative-Linkcheck Exit 0 (383 Links, 0 gebrochen).

Hinweis: fast-generic fuehrt den backlog-Aufruf fuer chronicler aus (chronicler hat kein Shell).

---

author: judge
created: 2026-12-27T12:26:50Z

---

## Votum: PASS (Judge, ACs #1–#5)

Geprüft gegen Commits 599742a..HEAD, opencode.jsonc, .opencode/oh-my-opencode-slim.json, Tests und die vorliegenden Voten.

AC-Bewertung:
- #1 Baseline: PASS — /tmp/opencode/omo-baseline-permissions.json (83894 B, 8 Agenten) und omo-baseline-agents.txt (192670 B), beide 12:27; vom Workroot als gültige Referenz bestätigt.
- #2 opencode.jsonc: PASS — eigenständig nachgeprüft: top-level Keys $schema/lsp/mcp/agents, kein top-level agent; agents.<id>.permissions für alle 8 Agenten exakt gleich Baseline (judge 62, orchestrator 102, smith 150, prover 94, warden 168, chronicler 128, documenter 106, fast-generic 77 — alle equal=True); JSONC gültig.
- #3 .opencode/oh-my-opencode-slim.json: PASS — kein permission/permissions-Schlüssel mehr; presets/agents mit description/skills_add/prompt/model erhalten; chronicler/documenter/fast-generic jetzt leere Objekte (einziger Inhalt war permission).
- #4 Tests/Regeln/Doku: PASS — omo_native_permissions.bats (+orchestrator_permissions/smith_proto_scope) prüfen native Arrays in opencode.jsonc (native_effective/assert_effective, nicht vakuum); AGENTS.md §0.3/§3, docs/workflow.md §7, CHANGELOG beschreiben Ist-Zustand (Chronicler PASS).
- #5 Gleichheit + Gates: PASS — eigenständiger 8/8-Vergleich equal=True (keine Ausweitung); Validator Test-Gate PASS (#1 + Nachtrag #2 zu bbd3473: alle Pflichtprüfungen grün, bats 191 ok/35 TASK-97, isolierter --standalone-Lauf Block=True/Diffs=0/Tail harmlos).

Gate-Lage: Test (validator PASS) → Judge (dieses Votum) → Review (paladin PASS, Should-Fix geschlossen) → Doku (chronicler PASS). Keine offenen Must-Fixes.

Commit-Trailer/Rollen: 41334d8+4e50382+bbd3473 prover (tests/unit), a2100c3 warden (Configs), 15b49ed governance (CHANGELOG/docs), 2dc5ca5 orchestrator (AGENTS.md); alle mit Role/Task TASK-97, keine fremden Dateien.

Hinweis: AC #6 (Merge, Worktree/Branch-Cleanup, Bus-Rückmeldung) wird direkt nach diesem Votum vom Orchestrator ausgeführt, nicht vorab verlangt.

Keine blockierenden Befunde.

---
<!-- COMMENTS:END -->
