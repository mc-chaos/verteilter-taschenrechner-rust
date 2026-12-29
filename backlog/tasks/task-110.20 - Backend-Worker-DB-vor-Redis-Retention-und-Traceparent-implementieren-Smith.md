---
id: TASK-110.20
title: >-
  Backend: Worker; DB-vor-Redis; Retention und Traceparent implementieren
  (Smith)
status: To Do
assignee: []
created_date: '2026-12-29T01:23:33Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.19
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 248000
workflow_history:
  - at: '2026-12-29T01:23:34Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: services/backend/. Implementiert Worker mit Semaphore und Pending-Limit; kontrolliertes Herunterfahren; PostgreSQL-Commit vor Redis-Stream-Publikation (XADD/EXPIRE); Statuswerte und Retention (Admin ungetrimmt; User Top-10); Timeout-Status; Weitergabe von traceparent vom gRPC-Metadatum in Worker und Stream-Eintrag. Fehler werden gemeldet; keine stillen Fallbacks. Macht die zugehoerigen Tests aus TASK-110.18 gruen ohne Testdateien zu aendern. Testart: cargo fmt/clippy/test.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Worker begrenzt parallele Auftraege per Semaphore und Pending-Limit und faehrt kontrolliert herunter
- [ ] #2 Ergebnis wird in PostgreSQL committet bevor der Redis-Stream per XADD publiziert wird
- [ ] #3 Status und Retention sind gemaess SPECS implementiert; Admin ungetrimmt; User Top-10
- [ ] #4 traceparent wird vom gRPC-Metadatum bis in Worker und Stream-Eintrag getragen und Fehlerpfade sind getestet
- [ ] #5 fmt; clippy und Tests sind gruen
<!-- AC:END -->
