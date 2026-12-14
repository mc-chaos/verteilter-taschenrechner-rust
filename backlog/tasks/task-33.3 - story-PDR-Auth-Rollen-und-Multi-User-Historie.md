---
id: TASK-33.3
title: '[story] PDR: Auth, Rollen und Multi-User-Historie'
status: Done
assignee: []
created_date: '2026-12-14 09:41'
updated_date: '2026-12-14 09:56'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 67000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ist-Zustand: keine Auth, globale Historie, kein TLS. Entscheidungen muessen fuer Rollen (Admin, User1, User2), Admin-Sicht, Retention und IdP/TLS dokumentiert werden. Vorbekannte Entscheidungen: C1 = Admin-Sicht als Union der neuesten 10 je Nutzer, max 30 Zeilen; C4 = Retention 10 nur fuer user1/user2, Admin ungetrimmt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Entscheidungen zu Nutzern/Rollen (Admin, User1, User2), Admin-Sicht, Retention (C1/C4), IdP und TLS dokumentiert
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 09:56
---
PDR-002 geschrieben (D1-D8: Nutzer/Rollen, Anzeige, Einzelzugriff, Retention, herrenlose Eintraege, Rauthy, step-ca-TLS, E2E); Buchstaben-Zuordnung C1-C3 als offener Punkt vermerkt.
---
<!-- COMMENTS:END -->
