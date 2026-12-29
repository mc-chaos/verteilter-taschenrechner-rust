---
id: TASK-110.11
title: 'Restart-Cut: App-Tests und App-Bats entfernen und Minimaltest anlegen (Prover)'
status: To Do
assignee: []
created_date: '2026-12-29T01:22:45Z'
labels: []
milestone: m-1
dependencies:
  - TASK-109
  - TASK-110.10
references:
  - docs/SPECS.md
  - docs/testing.md
documentation:
  - docs/testing.md
parent_task_id: TASK-110
priority: high
type: chore
ordinal: 239000
workflow_history:
  - at: '2026-12-29T01:22:46Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: prover. Schreibbereich: tests/ ohne Manifeste (tests/tests/; tests/e2e/; tests/robot/; tests/unit/). Entfernt alle app-spezifischen Rust-Tests; Playwright-Dateien; Robot-Suite und App-Bats (compose_*; stack_up; webui_*; db_*; collector_config; observability_signals; rauthy_bootstrap; leaf_renewal_metrics; run_e2e; run_robot_diagnostics). Governance-/Pipeline-Bats (skills_review_check; warden_scope; prevent_main_commit; pre_commit_secret_scan; pre_commit_markdown_links; commit_msg_task_trailer; check_docs; tpl_read_permissions; smith_proto_scope; orchestrator_permissions; omo_native_permissions; role_write_scope; check_relative_links; check_markdownlint) bleiben erhalten. Legt im minimalen Test-Workspace einen minimalen gruenen Test an. Testart: cargo test --manifest-path tests/Cargo.toml und bats tests/unit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 App-Tests unter tests/tests/; tests/e2e/ und tests/robot/ sowie App-Bats in tests/unit/ sind entfernt
- [ ] #2 Governance-/Pipeline-Bats bleiben erhalten
- [ ] #3 Ein minimaler Test im Test-Workspace belegt den gruenen Start
- [ ] #4 cargo test --manifest-path tests/Cargo.toml und bats tests/unit sind gruen
<!-- AC:END -->
