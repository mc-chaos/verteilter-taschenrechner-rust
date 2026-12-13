---
id: TASK-24
title: 'Mensch: F-37 – Signatur-Check der Container-Images entscheiden'
status: Done
assignee:
  - Mensch
created_date: '2026-12-13 14:32'
updated_date: '2026-12-13 15:29'
labels: []
dependencies: []
ordinal: 56000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Entscheiden ob über Digest-Pinning hinaus eine Signaturprüfung (z. B. cosign) für Container-Images eingeführt wird.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Entscheidung ist dokumentiert: Signaturprüfung einführen oder bewusst nur Digest-Pinning
- [x] #2 Bei Ja: Folge-Task für die Umsetzung ist angelegt
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-13 15:29
---
Entscheidung: kein Signatur-Check; Digest-Pinning als Kontrolle, Restrisiko benannt (docs/findings.md F-37).
---
<!-- COMMENTS:END -->
