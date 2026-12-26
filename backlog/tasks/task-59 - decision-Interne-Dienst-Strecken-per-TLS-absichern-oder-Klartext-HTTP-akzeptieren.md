---
id: TASK-59
title: >-
  [decision] Interne Dienst-Strecken per TLS absichern oder Klartext-HTTP
  akzeptieren
status: Done
assignee: []
created_date: '2026-12-17 21:12'
updated_date: '2026-12-18 14:36'
labels: []
dependencies: []
references:
  - docs/security-architecture.md
type: task
ordinal: 180000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Council einstimmig b. Entscheidung in PDR-0003 festgehalten: interne Strecken bleiben Klartext-HTTP, Netzsegmentierung ist die Grenze, Restrisiko dokumentiert. Keine TLS-Umstellung noetig; AC2 (bei TLS) entfaellt inhaltlich.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Entscheidung mit Begruendung als ADR oder PDR festgehalten
- [ ] #2 Bei TLS: step-ca-Leafs fuer interne Strecken und Doku nachgezogen
- [ ] #3 1
- [ ] #4 2
<!-- AC:END -->
