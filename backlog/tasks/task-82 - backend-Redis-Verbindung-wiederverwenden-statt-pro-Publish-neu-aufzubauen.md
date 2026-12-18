---
id: TASK-82
title: 'backend: Redis-Verbindung wiederverwenden statt pro Publish neu aufzubauen'
status: Done
assignee: []
created_date: '2026-12-17 21:17'
updated_date: '2026-12-18 18:18'
labels: []
dependencies: []
references:
  - services/backend/src/adapters/redis_publisher.rs
type: enhancement
ordinal: 203000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Messung belegt die Verbesserung (Roundtrips oder Latenz)
- [x] #2 Reconnect-Strategie ist getestet
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-18 18:18
---
Redis-Verbindung wird im Publisher wiederverwendet (vorher 2 Verbindungsaufbauten fuer 2 Publishes, nachher 1) und nach einem Abbruch genau einmal reconnectet (vorher 3 Verbindungen, nachher 2). Belegt durch tests/tests/redis_publisher_reuse.rs (vorher RED, jetzt gruen); calc-backend-Tests, fmt und clippy gruen.
---
<!-- COMMENTS:END -->
