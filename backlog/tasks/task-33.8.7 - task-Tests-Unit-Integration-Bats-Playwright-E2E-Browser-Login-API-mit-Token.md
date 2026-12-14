---
id: TASK-33.8.7
title: >-
  [task] Tests: Unit, Integration, Bats, Playwright-E2E (Browser-Login, API mit
  Token)
status: Done
assignee: []
created_date: '2026-12-14 11:57'
updated_date: '2026-12-14 15:27'
labels: []
dependencies: []
parent_task_id: TASK-33.8
ordinal: 81000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle prover
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 15:27
---
Vollstaendige Pruefkette auf main: cargo fmt/clippy/test (beide Workspaces), shellcheck, yamllint, markdownlint, Links, doctor gruen; bats tests/unit 128/128 nach Anpassung von compose_stack/stack_up an M11 (Port 8443, auth_net, neue Pflichtvariablen). Warden-Fix: Quoting in stack-up.sh --init-local-secrets. E2E (Playwright) bleibt manuelle Abnahme, da Stack+Credentials fehlen.
---
<!-- COMMENTS:END -->
