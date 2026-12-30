---
id: TASK-110.37
title: 'Test-Manifeste: tests/Cargo.toml und E2E-Manifest anlegen (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:40:21Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.10
  - TASK-110.11
references:
  - docs/SPECS.md
documentation:
  - docs/testing.md
parent_task_id: TASK-110
priority: high
type: task
ordinal: 265000
workflow_history:
  - at: '2026-12-29T01:40:22Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: tests/Cargo.toml; ggf. tests/e2e/package.json. Erstellt gepinnte Abhängigkeiten ohne '*'; Cargo-Test und Tooling reproduzierbar. Testart: cargo test --manifest-path tests/Cargo.toml; Shell/Lint für Manifeste.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 tests/Cargo.toml ist eigenstaendig mit gepinnten Abhängigkeiten und ohne '*'
- [ ] #2 tests/e2e/package.json ist angelegt, falls E2E-Suite entsteht
- [ ] #3 Cargo-Test und Tooling sind reproduzierbar
- [ ] #4 Die Manifeste bestehen Shell/Lint
<!-- AC:END -->
