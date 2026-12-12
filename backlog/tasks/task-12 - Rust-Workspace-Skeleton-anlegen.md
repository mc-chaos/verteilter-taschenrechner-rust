---
id: TASK-12
title: Rust-Workspace-Skeleton anlegen
status: In Progress
assignee: []
created_date: '2026-12-12 12:41'
updated_date: '2026-12-12 13:01'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: task
ordinal: 12000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Wurzelmanifest Cargo.toml ist Paket verteilter-taschenrechner 0.1.0 mit leerer Bibliothek src/lib.rs
- [ ] #2 Workspace-Mitglieder sind crates/calc-core services/backend services/frontend; tests ist ausgeschlossen
- [ ] #3 Kein Manifest verwendet Workspace-Vererbung
- [ ] #4 tests/Cargo.toml ist ein eigenstaendiges Workspace mit Pfadabhaengigkeiten auf die Projekt-Crates
- [ ] #5 scripts/cargo.sh fmt --all -- --check ist gruen
- [ ] #6 scripts/cargo.sh clippy --workspace --all-targets -- -D warnings ist gruen
- [ ] #7 scripts/cargo.sh test --workspace ist gruen
- [ ] #8 scripts/cargo.sh test --manifest-path tests/Cargo.toml ist gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: skeptic
created: 2026-12-12 13:01
---
Devil-Gate: No-Go fuer die unpraezisierte Fassung; Go nach Praezisierung (Bins mit fn main(), tests-Manifest als Paket mit Test-Target, explizite members+exclude). Umsetzung 6bd2125/13dc9b0 erfuellt dies.
---

author: validator
created: 2026-12-12 13:01
---
Test-Gate PASS bei Revision 13dc9b0: fmt Exit 0; clippy Exit 0; test --workspace Exit 0 (0 Tests); test --manifest-path tests/Cargo.toml Exit 0 (1 passed). Logs: worktrees/M0/task-12/tmp/gate-*.log. CLI-Aufruf durch fast-generic.
---

author: judge
created: 2026-12-12 13:01
---
Judge-Gate: pass. Alle 8 Abnahmekriterien einzeln belegt (Cargo.toml:2-11; tests/Cargo.toml:7-12; tests/tests/smoke.rs:6-10; Gate-Logs). CLI-Aufruf durch fast-generic.
---

author: paladin
created: 2026-12-12 13:01
---
Review-Gate: pass mit Auflage. Auflage tests/Cargo.lock-Ownership geschlossen: der Hook behandelt Cargo.lock als Smith-Manifest (060-role-write-scope:118-129), Commit 6bd2125 wurde mit Role: smith akzeptiert. CLI-Aufruf durch fast-generic.
---

author: chronicler
created: 2026-12-12 13:01
---
Doku-Gate: CHANGELOG.md neu angelegt; README.md und docs/PROJECT.md auf den bestaetigten Ist-Zustand aktualisiert. CLI-Aufruf durch fast-generic.
---
<!-- COMMENTS:END -->
