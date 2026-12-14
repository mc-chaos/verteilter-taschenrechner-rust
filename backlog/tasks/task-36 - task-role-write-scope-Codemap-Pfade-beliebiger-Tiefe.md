---
id: TASK-36
title: '[task] role-write-scope: Codemap-Pfade beliebiger Tiefe'
status: Done
assignee: []
created_date: '2026-12-14 20:11'
updated_date: '2026-12-14 20:18'
labels: []
dependencies: []
ordinal: 92000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der Hook .githooks/hooks/commit-msg/060-role-write-scope matcht fuer Role: orchestrator nur ^[^/]+/codemap\.md$, AGENTS.md erlaubt aber auch verschachtelte Codemaps. Muster auf beliebige Tiefe erweitern (z. B. (^|/)codemap\.md$), Bats-Tests ergaenzen. Menschliche Freigabe liegt vor (TASK-35, Option A).
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 20:18
---
Hook-Muster auf (^|/)codemap\.md$ erweitert; andere Pfade bleiben gesperrt (Trockentest). Bats 14/14.
---
<!-- COMMENTS:END -->
