---
id: TASK-34
title: 'Mensch: Offene Entscheidungen zu Rollen, Sichtbarkeit und IdP'
status: Done
assignee:
  - Mensch
created_date: '2026-12-14 09:41'
updated_date: '2026-12-14 20:11'
labels: []
dependencies: []
ordinal: 74000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Fuer M11 (AuthN/AuthZ, Multi-User, IdP, TLS) sind Entscheidungen noetig. Ist-Zustand: keine Auth, globale Historie, kein TLS. Vorbekannte Entscheidungen: C1 = Admin-Sicht als Union der neuesten 10 je Nutzer, max 30 Zeilen; C4 = Retention 10 nur fuer user1/user2, Admin ungetrimmt.

Offene Fragen:
- Drei Nutzer oder drei Rollen (z. B. admin/user1/user2 als Konten vs. Rollenmodell)?
- Sieht Admin die Historie aller Nutzer (siehe C1) oder nur eigene?
- Welche Bedeutung haben die Optionen C2/C3 aus den Devil-Bedingungen?
- IdP-Wahl: Kanidm oder Keycloak?
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 20:11
---
Entscheidungen dokumentiert (Quelle docs/pdr-0002-auth-rollen-und-per-user-historie.md): D1 drei Konten admin/user1/user2, Rollen admin/user. D2 Admin-Union max 30 (C1). D3 Einzelzugriff serverseitig, keine Existenz-Offenbarung (C2). D4 Retention 10 nur user, Admin ungetrimmt (C4). D5 Alt-Eintraege ohne Eigentuemer an admin, nichts geloescht (C3). D6 Rauthy 0.38.3. D7 step-ca + nginx TLS 8443. D8 E2E Browser-Login/API-Token.
---
<!-- COMMENTS:END -->
