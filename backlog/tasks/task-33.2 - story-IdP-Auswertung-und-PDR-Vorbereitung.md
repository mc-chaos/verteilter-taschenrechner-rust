---
id: TASK-33.2
title: '[story] IdP-Auswertung und PDR-Vorbereitung'
status: Done
assignee: []
created_date: '2026-12-14 09:40'
updated_date: '2026-12-14 09:53'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 66000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ist-Zustand: keine Authentifizierung, keine Autorisierung, kein TLS. Fuer M11 soll ein IdP im Compose-Setup den WebUI-Login tragen. Diese Story bewertet Kandidaten und bereitet die PDR-Entscheidung vor.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Rauthy und Keycloak im Compose-Spike verglichen; Login-Seite akzeptiert
- [x] #2 Vergleich dokumentiert (Funktionen, Footprint, OIDC, Containerbild)
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: warden
created: 2026-12-14 09:53
---
IdP-Spike abgeschlossen (Rauthy statt Kanidm auf Entscheid des Menschen): Keycloak 26.8.2 (477 MB, 17 s Start, OIDC erst nach sslRequired=NONE) vs Rauthy 0.38.3 (92 MB, ~1,5 s, OIDC 200, SQLite eingebettet, mehr Pflicht-Konfig). Empfehlung: Rauthy 0.38.3 mit gepinntem Tag.
---
<!-- COMMENTS:END -->
