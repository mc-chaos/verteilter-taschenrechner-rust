---
id: TASK-72
title: 'Backend: Absturz nach 202 vor Worker-Start sichtbar machen'
status: Done
assignee: []
created_date: '2026-12-17 21:15'
updated_date: '2026-12-18 17:53'
labels: []
dependencies: []
references:
  - services/backend/src/server.rs
type: enhancement
ordinal: 193000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Das Frontend erhaelt eine Fehlermeldung statt nur den 5000-ms-Timeout
- [x] #2 Der Fall ist durch einen Test abgedeckt
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-18 17:53
---
Worker-Absturz nach 202-Antwort vor Uebernahme wird jetzt als Fehler veroeffentlicht (publish_error mit calculation_id und traceparent) statt still haengen zu bleiben. Belegt durch tests/tests/backend_worker_spawn_failure.rs (vorher RED, jetzt gruen); calc-backend-Tests, fmt und clippy gruen.
---
<!-- COMMENTS:END -->
