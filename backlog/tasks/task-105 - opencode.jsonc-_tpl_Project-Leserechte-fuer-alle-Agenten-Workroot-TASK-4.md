---
id: TASK-105
title: 'opencode.jsonc: _tpl_Project-Leserechte fuer alle Agenten (Workroot TASK-4)'
status: Done
assignee: []
created_date: '2026-12-28T14:55:44Z'
updated_date: '2026-12-28T15:17:22Z'
field_updated_at:
  content: '2026-12-28T15:17:22.341Z'
  status: '2026-12-28T15:17:22.340Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 223000
workflow_history:
  - at: '2026-12-28T14:55:44Z'
    status: To Do
  - at: '2026-12-28T15:17:22Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Workroot TASK-4 (ausdrueckliche Freigabe des Menschen): In opencode.jsonc unter agents.<id>.permissions am Ende jeder Agentenliste (letzte Regel gewinnt) fuer alle vorhandenen Agenten vier Regeln anhaengen: external_directory allow auf ~/opencode/opencode-slim-test/_tpl_Project/*; edit deny, write deny, apply_patch deny auf ~/opencode/opencode-slim-test/_tpl_Project/*. Wirkung: Alle Agenten des Projekts duerfen _tpl_Project lesen (ohne Security-Freigabeanfrage); Schreiben/Aendern bleibt fuer alle gesperrt (auch documenter/chronicler mit edit * allow und orchestrator mit write allow); read-/env-Regeln und Shell-Regeln unveraendert; _tpl_Project nicht anfassen. Reload-Gate beachten und in der Rueckmeldung nennen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 opencode.jsonc enthaelt unter agents.<id>.permissions fuer alle vorhandenen Agenten (8) am Listenende die vier Regeln: external_directory allow, edit deny, write deny, apply_patch deny fuer ~/opencode/opencode-slim-test/_tpl_Project/*; uebrige Regeln und JSONC bleiben gueltig
- [x] #2 Tests/Belege: bats-Test pinnt die vier Regeln am Ende aller Agentenlisten (Last-Match-Wins) und sichert unveraenderte read-/env-/Shell-Regeln; JSONC-Validierung und Pruefung, dass Lesen aus _tpl_Project erlaubt und Schreiben gesperrt ist
- [x] #3 Doku/CHANGELOG nachgezogen (Ist-Zustand der Berechtigungen), Reload-Gate im Ergebnis benannt
- [x] #4 Gates gruen (Test, Judge, Devil/Review, Doku), Branch/PR/CI/Merge --no-ff, Main-Sync 0 0, Worktree/Branch aufgeraeumt, Rueckmeldung an Workroot mit PR/Merge/Sync/Beleg
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-28T15:08:00Z

---

PASS (Test-Gate TASK-105, Worktree M13/task-105-opencode-tpl-read, Branch M13/task-105-opencode-tpl-read, Basis caf251d, HEAD 411fa28). Arbeitsbaum bei Start/Ende sauber; Rollen-Hoheit je Commit ok (d127c80 backlog/tasks/task-105*, 85d6781 tests/unit/tpl_read_permissions.bats, 94152fe opencode.jsonc, 411fa28 CHANGELOG.md + docs/workflow.md); keine Secrets im Diff. Pflichtpruefungen (cwd Worktree, Logs /tmp/opencode/task105-validator-*.log): scripts/cargo.sh fmt --all -- --check exit 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings exit 0; scripts/cargo.sh test --workspace exit 0; scripts/cargo.sh test --manifest-path tests/Cargo.toml exit 0; shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* exit 0; yamllint . exit 0; bats tests/unit exit 0 (206 ok); scripts/doctor.sh exit 0; markdownlint AGENTS.md README.md CHANGELOG.md docs exit 0; python3 scripts/check-relative-links.py exit 0. TASK-105 spezifisch: bats tests/unit/tpl_read_permissions.bats 7/7 ok; JSONC-Parse exit 0; alle 8 Agenten (judge, orchestrator, smith, prover, warden, chronicler, documenter, fast-generic) haben exakt die letzten 4 Regeln external_directory allow / edit deny / write deny / apply_patch deny auf ~/opencode/opencode-slim-test/_tpl_Project/*; Diff opencode.jsonc nur +40/-8 (8 Komma-Zeilen + 32 Regeln), read-/env-/Shell-Regeln unveraendert; kein top-level agent. Regression: bats tests/unit/omo_native_permissions.bats tests/unit/orchestrator_permissions.bats tests/unit/smith_proto_scope.bats 35/35 ok (exit 0). Doku/CHANGELOG faktisch korrekt, keine Template-Reste, Linkcheck 0 gebrochen. HINWEIS Reload-Gate: opencode.jsonc-Aenderung wird erst nach Host-Reload der OpenCode-Session wirksam; opencode debug Laufzeit nicht gefordert/ausgefuehrt.

---

author: paladin
created: 2026-12-28T15:08:36Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat) Review TASK-105: PASS (Basis caf251d, HEAD 411fa28; Merge-Freigabe ja, vorbehaltlich gruener Gates; keine Must-Fix, keine Nice-to-Have).

1) Vollstaendigkeit/Exaktheit: Alle 8 Agenten (judge Z.137-140, orchestrator 247-250, smith 405-408, prover 507-510, warden 683-686, chronicler 819-822, documenter 933-936, fast-generic 1018-1021) tragen am ENDE der permissions-Liste exakt die 4 Regeln in Reihenfolge: external_directory allow, edit deny, write deny, apply_patch deny mit resource ~/opencode/opencode-slim-test/_tpl_Project/*. JSONC strukturell gueltig, Kommentare erhalten, uebrige Regeln unveraendert, kein top-level agent-Objekt; +40/-8 = 32 neue Regeln + 8 Komma-Anpassungen an den bisherigen Schlusszeilen; keine unerwarteten Dateien.

2) Wirkung/Last-Match: external_directory auf _tpl_Project/* == allow fuer alle (ueberschreibt vorheriges ask); edit/write/apply_patch auf _tpl_Project/* == deny fuer alle (auch chronicler/documenter mit edit docs allow und orchestrator mit write AGENTS allow); Gegenproben: orchestrator edit AGENTS.md allow, chronicler/documenter edit docs/guide.md allow, prover edit tests/** allow, smith edit src/main.rs allow, read allow, judge read lokale Umgebungsdatei deny, orchestrator shell backlog allow / git push deny, judge bash git commit deny, fast-generic bash echo hi allow. Read-/env-/Shell-Regeln unveraendert, keine Ausweitung fuer andere Pfade.

3) Tests: tests/unit/tpl_read_permissions.bats mit 7 substanziellen @test-Bloecken (JSONC-Struktur, Tail exakt, external_directory allow, edit/write/apply_patch deny, Gegenproben Schreibrechte ausserhalb, read/env, shell/bash); native_effective bricht bei fehlender permissions ab (kein vakuum-gruen); RED 2/7 vor Fix und GREEN 7/7 nach Fix sowie Regression 35/35 ueber Validator unabhaengig belegt. Keine Secrets im Test (ENV-Pfad-Fragmente bewusst statt Literal, kommentiert).

4) Doku/CHANGELOG: docs/workflow.md Z.183-199 beschreibt Ist-Zustand korrekt (4 Regeln am Ende, Lesen erlaubt, edit/write/apply_patch gesperrt, read-/env-/Shell-Regeln unveraendert, TASK-97-1:1-Migration); CHANGELOG.md Unreleased/Added Z.12-14 faktisch passend; keine Host-Reload-Behauptung.

5) Rollen-Hoheit: d127c80 Role backlog -> backlog/tasks/task-105*; 85d6781 Role prover -> tests/unit/tpl_read_permissions.bats; 94152fe Role warden -> opencode.jsonc; 411fa28 Role governance -> docs/workflow.md + CHANGELOG.md. _tpl_Project nicht angefasst, keine Secrets.

---

author: validator
created: 2026-12-28T15:10:07Z

---

Nachtrag PASS zu HEAD fa46d83 (Delta-Nachpruefung Test-Gate TASK-105; vorheriges Test-Gate-PASS zu HEAD 411fa28 gilt fort). Geprueft cwd Worktree M13/task-105-opencode-tpl-read: git diff 411fa28..fa46d83 --stat = nur CHANGELOG.md (+4/-3), Commit-Trailer Role: governance, Task: TASK-105; git status --porcelain = nur backlog/tasks/task-105…md (Votum-Kommentar, nicht committet); markdownlint AGENTS.md README.md CHANGELOG.md docs exit 0 (Log /tmp/opencode/task105-validator-delta-markdownlint.log); python3 scripts/check-relative-links.py exit 0 (Log /tmp/opencode/task105-validator-delta-links.log); kein Secret-Treffer im Delta. CHANGELOG-Wortlaut entfernt die read-only-Ueberhoehung und beschreibt nun korrekt external_directory allow auf ~/opencode/opencode-slim-test/_tpl_Project/*, edit/write/apply_patch deny und unveraenderte Shell-Regeln. Unveraenderte Dateien: Cargo-/bats-/Lint-/JSONC-/Regression-Nachweise aus dem PASS zu 411fa28 gelten fort. Reload-Gate-Hinweis (Host-Reload fuer opencode.jsonc) bleibt gueltig.

---

author: chronicler
created: 2026-12-28T15:10:27Z

---

(eingetragen durch fast-generic, da chronicler kein Shell/backlog hat) Doku-Gate TASK-105 (HEAD fa46d83): PASS. Der neue Changelog-Eintrag grenzt die external_directory-Freigabe auf den angegebenen Pfad ein, nennt die drei verweigerten Aktionen (edit, write, apply_patch) und haelt fest, dass Shell-Regeln unveraendert bleiben; die Ueberhoehung read-only ist behoben. Abschnitt 7 in docs/workflow.md stimmt mit opencode.jsonc ueberein: Die vier Regeln stehen bei allen acht Agenten am Ende ihrer Berechtigungslisten; bestehende read-, env- und Shell-Regeln bleiben unberuehrt. Es wird kein Reload-Verhalten behauptet.

---

author: paladin
created: 2026-12-28T15:10:35Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat) Delta-Review TASK-105 (HEAD fa46d83): PASS (finales Votum; vorheriges Review-PASS zu 411fa28 gilt fort). Geprueft: CHANGELOG.md Unreleased/Added Z.12-15; neuer Wortlaut nennt external_directory allow auf ~/opencode/opencode-slim-test/_tpl_Project/*, edit/write/apply_patch deny und unveraenderte Shell-Regeln; die Ueberhoehung read-only ist entfernt. Faktisch uebereinstimmend mit opencode.jsonc, Scope nur CHANGELOG.md (+4/-3) Role governance, keine weiteren Dateien, keine Secrets. Keine Must-Fix-/Nice-to-Have-Befunde.

---

author: judge
created: 2026-12-28T15:16:49Z

---

PASS (mit Auflage) — Judge-Gate TASK-105 (Workroot TASK-4), Worktree M13/task-105-opencode-tpl-read, Branch M13/task-105-opencode-tpl-read, Basis caf251d, HEAD fa46d83.

AC #1 erfuellt: opencode.jsonc traegt bei allen 8 Agenten exakt die vier Regeln am Listenende (judge Z.137-140, orchestrator Z.247-250, smith Z.405-408, prover Z.507-510, warden Z.683-686, chronicler Z.819-822, documenter Z.933-936, fast-generic Z.1018-1021): external_directory allow, edit deny, write deny, apply_patch deny auf ~/opencode/opencode-slim-test/_tpl_Project/*. JSONC gueltig (jsonc-parser: 0 Fehler; Top-Level-Keys $schema,lsp,mcp,agents; kein top-level "agent"); Diff +40/-8, Kommentare und uebrige Regeln unveraendert.

AC #2 erfuellt: tests/unit/tpl_read_permissions.bats mit 7 @test-Bloecken; selbst ausgefuehrt 7/7 ok. RED 2/7 vor Fix belegt durch /tmp/opencode/task105-prover-red.log (Tests 2 und 3 rot). Deckt Last-Match-Wins (Tail exakt, external_directory allow, edit/write/apply_patch deny fuer alle 8) und Gegenproben (chronicler/documenter edit docs allow, orchestrator edit AGENTS.md allow, prover edit tests/** allow, smith edit src allow, read allow, judge read env deny, shell/bash unveraendert); JSONC-Validierung in Test 1. Kein Reload-Wirksamkeits-Anspruch; Reload-Gate im Validator-Votum benannt.

AC #3 erfuellt: docs/workflow.md Z.187-192 und CHANGELOG.md Unreleased/Added Z.12-15 faktisch korrekt (external_directory allow, edit/write/apply_patch deny, Shell unveraendert; kein read-only-Anspruch mehr).

AC #4 teilweise: Gates gruen (Validator Test-Gate PASS + Delta zu fa46d83; Paladin Review PASS + Delta-Review PASS; chronicler Doku-Gate PASS), Branch vorhanden, Rollen-Hoheit je Commit korrekt (d127c80 backlog, 85d6781 prover, 94152fe warden, 411fa28 und fa46d83 governance).

Auflage: In AC #4 offen sind PR/CI, Merge --no-ff, Main-Sync 0 0, Worktree/Branch-Cleanup und Rueckmeldung an Workroot. Nach dem Merge belegen, AC #4 abhaken, Task auf Done setzen. Keine Secrets; kein Commit/Push durch den Judge.

---
<!-- COMMENTS:END -->
