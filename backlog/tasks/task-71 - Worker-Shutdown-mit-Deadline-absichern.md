---
id: TASK-71
title: 'Worker: Shutdown mit Deadline absichern'
status: Done
assignee: []
created_date: '2026-12-17 21:15'
updated_date: '2026-12-18 17:36'
labels: []
dependencies: []
references:
  - services/backend/src/worker.rs
type: enhancement
ordinal: 192000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Shutdown wartet hoechstens eine konfigurierbare Frist
- [x] #2 Haengende Tasks werden gemeldet statt unbegrenzt zu blockieren
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-18 16:14
---
Validator review: Shutdown lacks deadline mechanism. Current shutdown() blocks indefinitely on semaphore acquire_many() without timeout. Acceptance criteria unmet: (1) no configurable deadline, (2) pending tasks not reported. Feature implementation required.
---

author: smith
created: 2026-12-18 17:36
---
Shutdown mit Deadline implementiert: shutdown_with_deadline(Duration) begrenzt das Warten auf laufende Tasks per Timeout und liefert ShutdownReport { completed, running_tasks }; shutdown() nutzt eine Default-Deadline. Belegt durch tests/tests/worker_shutdown_deadline.rs (vorher RED, jetzt gruen); calc-backend-Tests, fmt und clippy gruen.
---
<!-- COMMENTS:END -->
