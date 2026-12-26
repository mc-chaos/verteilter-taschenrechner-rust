---
id: TASK-92
title: 'redis auf 1.8.5 heben (Dependabot PR #27, #29)'
status: Done
assignee: []
created_date: '2026-12-24 21:44'
updated_date: '2026-12-24 21:46'
labels: []
dependencies: []
type: chore
ordinal: 213000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dependabot hebt redis auf 1.8.5. PR #27 aktualisiert die Test-Cargo-Lockdatei; PR #29 aktualisiert Workspace-Lockfile und Service-Manifeste.

Quelle: Dependabot PR #27 und #29 (mc-chaos/verteilter-taschenrechner-rust).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 services/backend/Cargo.toml nutzt redis =1.8.5
- [x] #2 services/frontend/Cargo.toml nutzt redis =1.8.5
- [x] #3 Cargo.lock (Wurzel) ist auf redis 1.8.5 aktualisiert
- [x] #4 tests/Cargo.lock ist auf redis 1.8.5 aktualisiert
- [x] #5 PR #27 und PR #29 sind in main gemergt
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: fast-generic
created: 2026-12-24 21:46
---
PR #29 gemergt (Merge-Commit 5eb24a0b6662fff205cf9b1780af767925f03fea, Workspace/Cargo.lock+Service-Manifeste). PR #27 gemergt (Merge-Commit 959b1d7121e7c76e8533ce83884e3c6a489d869a, tests/Cargo.lock). CI grün (alle Checks pass).
---
<!-- COMMENTS:END -->
