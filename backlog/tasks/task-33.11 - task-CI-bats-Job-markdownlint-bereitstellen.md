---
id: TASK-33.11
title: '[task] CI-bats-Job: markdownlint bereitstellen'
status: Done
assignee: []
created_date: '2026-12-14 22:18'
updated_date: '2026-12-14 22:21'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 95000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der Job Unit-Tests (bats) in .github/workflows/ci.yml installiert nur bats und python3-yaml. tests/unit/check_markdownlint.bats ruft das echte Skript auf und scheitert ohne markdownlint im PATH (3 Tests, Exit 1). Der Lint-Job installiert markdownlint-cli bereits. Warden stellt markdownlint auch im bats-Job bereit (oder dokumentiert begruendet, warum die Tests ohne Tool skippen).
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 22:21
---
markdownlint-cli im bats-Job installiert und PATH gesetzt; check_markdownlint.bats 3/3 gruen; yamllint 0.
---
<!-- COMMENTS:END -->
