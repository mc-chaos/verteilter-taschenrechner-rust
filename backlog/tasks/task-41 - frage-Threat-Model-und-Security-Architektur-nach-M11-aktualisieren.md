---
id: TASK-41
title: '[frage] Threat-Model und Security-Architektur nach M11 aktualisieren?'
status: Done
assignee:
  - Mensch
created_date: '2026-12-15 13:48'
updated_date: '2026-12-15 14:25'
labels: []
dependencies: []
ordinal: 108000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
docs/threat-model.md und der Abschnitt Vertrauensgrenzen in docs/security-architecture.md beschreiben den anonymen Stand vor M11 (keine Nutzer-Auth, globaler Verlauf, ohne Rauthy/step-ca). Seit PDR-002/ADR-002 gibt es Login, Rollen und per-User-Historie. Entscheidung des Menschen: aktualisieren lassen (governance/chronicler)?
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 14:25
---
Threat-Model und Security-Architektur auf M11-Auth-Stand aktualisiert (Rauthy, step-ca, Rollen, per-User-Historie, Restgrenzen). Paladin-Review PASS ohne Blocker, Hinweise eingearbeitet. Volle Kette gruen.
---
<!-- COMMENTS:END -->
