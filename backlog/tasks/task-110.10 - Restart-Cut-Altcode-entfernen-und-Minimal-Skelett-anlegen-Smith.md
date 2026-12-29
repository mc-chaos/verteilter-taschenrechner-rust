---
id: TASK-110.10
title: 'Restart-Cut: Altcode entfernen und Minimal-Skelett anlegen (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:22:40Z'
labels: []
milestone: m-1
dependencies:
  - TASK-109
references:
  - docs/SPECS.md
  - docs/workflow.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: chore
ordinal: 238000
workflow_history:
  - at: '2026-12-29T01:22:41Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: src/; crates/; services/backend/; services/frontend/; services/webui/; proto/; Cargo.toml; Cargo.lock; tests/Cargo.toml; tests/Cargo.lock. Entfernt alle alten Rust-/Service-Artefakte des Taschenrechners und legt das minimale gruene Workspace-Skelett nach Option (i) der Restart-Analyse an: Root-Paket verteilter-taschenrechner 0.1.0 mit leerer Bibliothek src/lib.rs; Workspace ohne Altmitglieder; eigenstaendiges tests/Cargo.toml mit minimalem Testziel. Testart: cargo fmt/clippy/test ueber scripts/cargo.sh.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Alte Rust-/Service-Artefakte in den genannten Pfaden sind entfernt
- [ ] #2 Minimales Workspace-Skelett mit Root-Paket 0.1.0 und leerer src/lib.rs besteht
- [ ] #3 tests/Cargo.toml ist eigenstaendig ohne Pfadabhaengigkeiten auf Altcrates
- [ ] #4 cargo fmt --all -- --check und clippy und test --workspace sowie tests/Cargo.toml sind gruen
<!-- AC:END -->
