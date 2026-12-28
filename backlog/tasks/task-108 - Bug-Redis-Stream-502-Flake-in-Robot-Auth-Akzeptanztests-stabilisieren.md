---
id: TASK-108
title: 'Bug: Redis-Stream-502-Flake in Robot-Auth-Akzeptanztests stabilisieren'
status: To Do
assignee: []
created_date: '2026-12-28T23:05:50Z'
labels: []
dependencies: []
priority: medium
type: bug
ordinal: 226000
workflow_history:
  - at: '2026-12-28T23:05:50Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Wiederkehrender transienter Fehler im nicht-required CI-Job Robot-Akzeptanztests (Auth): Submit Calculation /api/calculate liefert HTTP 502 mit Detail 'Der Redis-Stream ist nicht erreichbar: Der Redis-Stream konnte nicht gelesen werden.' Dadurch scheitern sporadisch AC #7 (Login als anderer Nutzer nach Logout) und AC #8 (Historie je Nutzer getrennt). Beobachtet bei PR #52, #54, #55, #57, #58 (jeweils einzelne oder beide Jobs, Laufzeit ca. 9-12 min); dieselben Tests laufen in anderen Laeufen gruen. Vermutete Richtung: Timing/Wettlauf beim Redis-Stream oder Stack-Start in CI, fehlende Verbindungs-Timeouts/Retries. Task durch Workroot als akzeptierter Flake bestaetigt (nicht required); Ursache eingrenzen und stabilisieren.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Ursache des Redis-Stream-502-Flakes in Robot-Auth-Akzeptanztests eingegrenzt und dokumentiert
- [ ] #2 Fix oder Stabilisierung umgesetzt mit Test oder reproduzierbarem Nachweis
- [ ] #3 Robot-Auth-Akzeptanztest laeuft ohne Redis-502-Flake durch
- [ ] #4 Doku und CHANGELOG aktualisiert und Gates gruen sowie PR gemergt und Task Done
<!-- AC:END -->
