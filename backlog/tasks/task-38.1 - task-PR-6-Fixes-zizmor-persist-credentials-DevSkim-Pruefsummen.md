---
id: TASK-38.1
title: '[task] PR #6 Fixes: zizmor persist-credentials, DevSkim-Pruefsummen'
status: Done
assignee: []
created_date: '2026-12-15 13:45'
updated_date: '2026-12-15 13:52'
labels: []
dependencies: []
parent_task_id: TASK-38
ordinal: 107000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rote Checks auf PR #6: (a) zizmor warning[artipacked] in .github/workflows/devskim.yml:25-26 - actions/checkout ohne persist-credentials: false; (b) DevSkim #338/#339 DS173237 auf ACTIONLINT_SHA256/ZIZMOR_SHA256 in .github/workflows/workflow-lint.yml - Pruefsummen, keine Geheimnisse, inline suppressen wie in osv-scanner.yml; (c) DevSkim #340 DS162092 auf localhost/calc-rust-toolchain in .github/workflows/release.yml - lokaler Image-Name, kein Debug-Code.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 13:52
---
persist-credentials in devskim.yml, DevSkim-Inline-Suppression fuer ACTIONLINT/ZIZMOR-SHA256 und localhost-Image. Volle Kette gruen.
---
<!-- COMMENTS:END -->
