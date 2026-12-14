---
id: TASK-33.6
title: '[story] Design: Rollenmodell, Datenmodell, Trust Boundaries'
status: Done
assignee: []
created_date: '2026-12-14 09:41'
updated_date: '2026-12-14 11:47'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 70000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ist-Zustand: keine Auth, globale Historie, kein TLS. Das Design konkretisiert Rollenmodell, Datenmodell fuer per-User-Historie (C1/C4: Admin sieht Union der neuesten 10 je Nutzer, max 30; Retention 10 nur fuer user1/user2, Admin ungetrimmt) und Trust Boundaries zwischen allen Komponenten.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 11:47
---
Design-Dokument docs/design-auth.md geschrieben: Trust Boundaries, Login-/Session-, Berechnungs-, Historie-/Einzelabruf- und Telemetrie-Ablaeufe, Rechte-Matrix, Datenmodell, SQL-Skizzen, Fehlersemantik, offene Punkte.
---
<!-- COMMENTS:END -->
