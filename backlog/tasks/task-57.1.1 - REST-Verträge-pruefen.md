---
id: TASK-57.1.1
title: REST-Verträge pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:07'
labels: []
dependencies: []
references:
  - docs/SPECS.md
parent_task_id: TASK-57.1
type: task
ordinal: 172000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Felder und Reihenfolge und Statuscodes und Fehlertexte aller vier Endpunkte sind geprueft
- [x] #2 Auth-Anforderungen und die einheitliche 404 sind belegt
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:07
---
Read-only-Pruefung der REST-Vertraege (SPECS.md Abschnitte 3 und 15) gegen services/frontend/src/api.rs, auth.rs und die Tests.
POST /api/calculate: Request-Reihenfolge, Erfolgsfelder (api.rs:622-631), Fehler 422/502/504/503 mit exakten Texten (api.rs:473-644), 8 Vertragstests.
GET /api/history: {items}, Feldreihenfolge (api.rs:887-897), user 10 / admin Union max. 30 (frontend_auth.rs:1142-1198), 503-Text (api.rs:650-652), Tests.
GET /api/results/{id}: Rechte-Matrix own/admin/timeout, einheitlich 404 (api.rs:745-747), 404 offenbart keine ID, Owner aus Session statt Header (frontend_auth.rs:998-1113).
GET /api/health: 8 Felder in Reihenfolge (api.rs:780-790), 200 nur bei db und mq ok (api.rs:774-778), Collector beeinflusst Status nicht; 6 Tests.
Auth: geschuetzte Routen unter require_session mit 401 und Bearer-Challenge (api.rs:131-139, auth.rs:966-996); Ausnahmen /api/health und /healthz; id_token wird abgelehnt.
Ergebnis: all green, keine Vertragsabweichung.
Hinweise (keine Maengel): F-04 - ein nicht-authentifizierter calculate-Handler existiert separat im offenen Router (api.rs:112-122, 192-200); die Produktionsrouten sind geschuetzt (Tests belegen 401), die Doku sollte den Zweck klaeren. F-15 - collector_healthy beeinflusst den HTTP-Status bewusst nicht.
AC1 und AC2 erfuellt.
---
<!-- COMMENTS:END -->
