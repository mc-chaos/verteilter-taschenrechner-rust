---
id: TASK-56.2.2
title: Doku und Migrationen nachziehen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-18 07:31'
labels: []
dependencies: []
references:
  - services/db/migrations
parent_task_id: TASK-56.2
type: docs
ordinal: 171000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Schema-Doku entspricht den Migrationen
- [x] #2 Jede neue Migration ist idempotent und validiert
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-18 07:31
---
Pruefung: Die Schema-Doku (SPECS Abschnitt 5) entspricht den Migrationen V1-V3 (11 Spalten, Constraints, Indizes; Belege aus TASK-56.1.1). Es wird keine neue Migration angelegt: Der offene V2-Punkt (admin_sub/PGOPTIONS) ist als TASK-66 erfasst, der optionale Index als TASK-67 und die Retention-Doku als TASK-68.
AC1 (Doku entspricht den Migrationen) erfuellt; AC2 (neue Migration idempotent und validiert) erfuellt, weil keine neue Migration hinzukommt - die bestehenden sind in TASK-56.1.1 bewertet.
---
<!-- COMMENTS:END -->
