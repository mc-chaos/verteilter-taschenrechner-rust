---
id: TASK-57.2.1
title: Konsistenz SPECS und Implementierung und Tests pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:15'
labels: []
dependencies: []
references:
  - docs/SPECS.md
parent_task_id: TASK-57.2
type: task
ordinal: 174000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Jede Abweichung nennt die drei betroffenen Stellen
- [x] #2 Spec-Aenderungen sind als Befund markiert (keine stille Aenderung)
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:15
---
Read-only-Konsistenzpruefung SPECS gegen Implementierung und Tests (Abschnitte 2-5, 15).
Abweichungen:
B-001 mittel - GET /api/results/{id}: SPECS verlangt bei jedem Fehlschlag 404 (SPECS.md:181-189, 750-752); Code liefert bei Reader-ungebunden/DB-Fehler 503 mit Detail (api.rs:725-741, 745-747), Test bestaetigt 503 (frontend_auth.rs:1454-1459).
B-002 niedrig - GET /api/history: SPECS sagt DB-Fehlerformat 'nicht festgelegt' (SPECS.md:214-216); Code/Test fixieren 503 + 'Der Verlauf ist derzeit nicht verfuegbar.' (api.rs:666-673, 697-704; frontend_auth.rs:1440-1448).
B-003 mittel - OTLP: Session-401 ist umgesetzt (api.rs:134-143, auth.rs:963-1003, Test frontend_auth.rs:898-918), aber die in SPECS geforderte Produzenten-OIDC-Pruefung und das stille Verwerfen sind im Frontend nicht umgesetzt und nicht getestet (api.rs:830-896, otel.rs:63-167; SPECS.md:256-260, 721-739, 752-756).
Konsistent und ohne Abweichung: Zahlenvertrag und Fehlertexte (Abschnitt 2), REST-Vertrag (3), SOAP (4), Redis-Stream (5), History-/Einzelzugriff-Datenpfad (15).
AC1 (drei Stellen je Abweichung) und AC2 (Spec-Aenderungen als Befund markiert) erfuellt.
---
<!-- COMMENTS:END -->
