---
id: TASK-99
title: Dependabot-Bumps PRs 40-48 koordiniert integrieren
status: Done
assignee: []
created_date: '2026-12-28T12:04:22Z'
updated_date: '2026-12-28T12:23:33Z'
field_updated_at:
  content: '2026-12-28T12:23:33.034Z'
  status: '2026-12-28T12:23:33.034Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 219000
workflow_history:
  - at: '2026-12-28T12:04:23Z'
    status: To Do
  - at: '2026-12-28T12:23:33Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ticket RUND-2026-12-28-GH-CHECK: 9 offene Dependabot-PRs (#40-#48) buendeln 4 Update-Gruppen, die sich in Manifesten/Lockfiles ueberschneiden und teils Rust-Konflikte erzeugen (tests/Cargo.toml pinned =1.54.2 / tonic 0.14.10 gegen Services): tokio 1.54.2->1.55.0 (#45,#46), tonic/tonic-prost/tonic-prost-build 0.14.10->0.14.11 (#40,#41,#44), quick-xml 0.42.0->0.43.0 (#43,#47), uuid 1.29.3->1.30.0 (#42,#48). Statt 9 Einzelmerges ein gemeinsamer koordinierter Bump (Manifeste: crates/calc-core/Cargo.toml, services/backend/Cargo.toml, services/frontend/Cargo.toml, tests/Cargo.toml; Lockfiles: Cargo.lock + tests/Cargo.lock). Danach die 9 Dependabot-PRs mit Verweis schliessen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Manifeste und beide Lockfiles auf tokio 1.55.0, tonic/tonic-prost/tonic-prost-build 0.14.11, quick-xml 0.43.0, uuid 1.30.0 angehoben; keine sonstigen Abhaengigkeitsaenderungen
- [x] #2 Rust-Pruefungen (fmt, clippy, cargo test workspace + tests) gruen, Aufloesung ohne Versionskonflikt
- [x] #3 Alle Pflichtchecks/gates gruen, PR gemergt, CI gruen
- [x] #4 Die 9 Dependabot-PRs #40-#48 mit Verweis auf den Merge-PR begruendet geschlossen
- [x] #5 Worktree/Branch aufgeraeumt, main sauber
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-28T12:17:31Z

---

Test-Gate PASS (validator, Worktree M13/task-99-dependabot-bumps, HEAD 7e58ec4, Basis 2835e8f).

Diff-/Rollen-Befund: Commit 7e58ec4 traegt Role: smith / Task: TASK-99 und aendert genau 6 Dateien: crates/calc-core/Cargo.toml, services/backend/Cargo.toml, services/frontend/Cargo.toml, tests/Cargo.toml, Cargo.lock, tests/Cargo.lock (Manifeste/Lockfiles = smith-Hoheit). Nur erwartete Versionsbumps: tokio 1.54.2->1.55.0, tonic/tonic-prost/tonic-prost-build 0.14.10->0.14.11, quick-xml 0.42.0->0.43.0, uuid 1.29.3->1.30.0; Features unveraendert, keine unerwarteten Abhaengigkeiten. In beiden Lockfiles zusaetzlich nur transitive Anpassung windows-link 0.101.0 (und windows-link-Referenz 0.2.1) sowie Checksums; keine Secret-Muster im Diff.

Pflichtpruefungen (Logs /tmp/opencode/task99-validator-*.log, sequenziell):
- scripts/cargo.sh fmt --all -- --check: Exit 0
- scripts/cargo.sh clippy --workspace --all-targets -- -D warnings: Exit 0
- scripts/cargo.sh test --workspace: Exit 0 (11 Suites, 52 passed, 0 failed, 0 ignored)
- scripts/cargo.sh test --manifest-path tests/Cargo.toml: Exit 0 (21 Suites, 213 passed, 0 failed, 1 ignored)
- scripts/cargo.sh test --locked --workspace: Exit 0 (Lockfiles konsistent, 52 passed, 0 failed)
- shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/*: Exit 0
- yamllint .: Exit 0
- bats tests/unit: Exit 0 (191 ok, 0 not ok, 1 vorbestehender Skip M6-T7 DB-Image)
- scripts/doctor.sh: Exit 0 (Projektbasis ist gesund)
- markdownlint AGENTS.md README.md CHANGELOG.md docs: Exit 0
- python3 scripts/check-relative-links.py: Exit 0 (383 Links, 0 gebrochen)

Aufloesung: Beide Lockfiles enthalten exakt quick-xml 0.43.0, tokio 1.55.0, tonic/tonic-prost/tonic-prost-build 0.14.11, uuid 1.30.0 (jeweils ohne konkurrierende Altversion); keine Versionskonflikte.

Votum: PASS.

---

author: paladin
created: 2026-12-28T12:17:56Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat)

Review TASK-99: PASS. Geprueft statisch (Diff 2835e8f..7e58ec4): Alle 4 Bump-Gruppen in allen 4 Manifesten und beiden Lockfiles identisch (tokio 1.55.0; tonic/tonic-prost/tonic-prost-build 0.14.11; quick-xml 0.43.0; uuid 1.30.0), Pin-Stil = erhalten, keine Alt-Versionen ausser transitivem tonic-types 0.14.10 (nicht Teil des Bump-Sets, von Cargo konfliktfrei aufgeloest), keine Feature-/Profil-Aenderungen, keine unerwarteten Lockfile-Crates ausser transitivem windows-link 0.2.1 (durch tokio 1.55), keine sicherheitskritische Verschaerfung, Routine-Bumps. Rollen-Hoheit: alle 6 Dateien Manifeste -> Role: smith korrekt. Kein CHANGELOG-Eintrag noetig (type chore, analog TASK-92/93). Kein Must-Fix, kein Nice-to-have; Merge-Freigabe ja.

---

author: chronicler
created: 2026-12-28T12:18:29Z

---

(eingetragen durch fast-generic, da chronicler kein Shell/backlog hat) Doku-Gate TASK-99: PASS. Fuer die reinen Dependency-Versionserhoehungen (tokio 1.55.0, tonic/tonic-prost/tonic-prost-build 0.14.11, quick-xml 0.43.0, uuid 1.30.0) ist keine README-, docs- oder CHANGELOG-Aktualisierung erforderlich: README und CHANGELOG enthalten keine festen Versionen der betroffenen Crates; docs/ nennt teils Crate-Namen oder fachliche UUID-Vertraege, aber keine nun veralteten Versionen; die neuen Versionen werden in README, docs/ und CHANGELOG nicht referenziert. CHANGELOG-Konvention: kein Eintrag noetig (analog TASK-92/93, type chore). Keine Dateien geaendert.

---

author: judge
created: 2026-12-28T12:22:44Z

---

Judge-Gate TASK-99: PASS (mit Auflage vor Done).
AC #1 erfuellt: Diff 2835e8f..7e58ec4 aendert genau 4 Manifeste + 2 Lockfiles (crates/calc-core/Cargo.toml, services/backend/Cargo.toml, services/frontend/Cargo.toml, tests/Cargo.toml, Cargo.lock, tests/Cargo.lock). Beide Lockfiles enthalten exakt tokio 1.55.0, tonic/tonic-prost/tonic-prost-build 0.14.11, quick-xml 0.43.0, uuid 1.30.0 (per grep Stichprobe bestaetigt); nur transitive windows-link-Anpassung 0.101.0/0.2.1; tonic-types 0.14.10 bleibt transitiv, keine sonstigen Abhaengigkeitsaenderungen.
AC #2 erfuellt: /tmp/opencode/task99-validator-exit.log alle Checks Exit 0 (fmt, clippy, test workspace, test tests-manifest, shellcheck, yamllint, bats, doctor, markdownlint, relative-links); doctor.sh 'Projektbasis ist gesund'; test-workspace-locked Exit 0 belegt konsistente Lockfiles; keine konkurrierenden Altversionen.
AC #3 (PR/Merge/CI), #4 (9 Dependabot-PRs schliessen), #5 (Worktree/Branch aufraeumen) Merge-bedingt ausstehend; jetzt pruefbare Teile (Pflichtchecks, Gates) gruen.
Rollen-Hoheit: Commit 7e58ec4 Role: smith / Task: TASK-99, nur Manifeste/Lockfiles (smith korrekt). Typ chore zulaessig. Voten Test (validator PASS), Review (paladin PASS), Doku (chronicler PASS) ausreichend belegt.
Auflage vor Done: AC #3-#5 nach Merge/CI/PR-Aufraeumen belegen und abhaken.

---
<!-- COMMENTS:END -->
