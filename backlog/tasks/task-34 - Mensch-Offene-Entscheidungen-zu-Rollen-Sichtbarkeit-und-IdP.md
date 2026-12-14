---
id: TASK-34
title: 'Mensch: Offene Entscheidungen zu Rollen, Sichtbarkeit und IdP'
status: To Do
assignee:
  - Mensch
created_date: '2026-12-14 09:41'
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
