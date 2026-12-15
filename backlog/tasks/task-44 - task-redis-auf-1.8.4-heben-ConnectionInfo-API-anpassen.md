---
id: TASK-44
title: '[task] redis auf 1.8.4 heben: ConnectionInfo-API anpassen'
status: Done
assignee: []
created_date: '2026-12-15 19:32'
updated_date: '2026-12-15 19:40'
labels: []
dependencies: []
ordinal: 112000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dependabot-PR #20/#10 rot: redis 1.8.4 macht Felder von redis::ConnectionInfo privat (services/backend/src/adapters/redis_publisher.rs:56-58). Upgrade in Haupt- und Test-Workspace uebernehmen und Code auf die oeffentliche API umstellen. Danach Dependabot-PRs schliessen.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 19:40
---
redis 1.8.4 uebernommen, ConnectionInfo-API auf Getter umgestellt. Volle Kette gruen.
---
<!-- COMMENTS:END -->
