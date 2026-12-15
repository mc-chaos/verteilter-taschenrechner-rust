---
id: TASK-40.3
title: '[task] quick-xml auf 0.42 heben'
status: Done
assignee: []
created_date: '2026-12-15 19:45'
updated_date: '2026-12-15 19:52'
labels: []
dependencies: []
parent_task_id: TASK-40
ordinal: 113000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dependabot-PR #17/#18 rot: quick-xml 0.42.0 bricht die API in calc-core (18 Compile-Fehler). Upgrade in Haupt- und Test-Workspace uebernehmen und Code migrieren. Danach Dependabot-PRs schliessen.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 19:52
---
quick-xml 0.42.0 uebernommen, soap.rs auf die neue str-basierte API migriert. Volle Kette gruen.
---
<!-- COMMENTS:END -->
