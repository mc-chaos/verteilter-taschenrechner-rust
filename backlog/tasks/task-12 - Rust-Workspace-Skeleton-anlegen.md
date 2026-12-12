---
id: TASK-12
title: Rust-Workspace-Skeleton anlegen
status: To Do
assignee: []
created_date: '2026-12-12 12:41'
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
