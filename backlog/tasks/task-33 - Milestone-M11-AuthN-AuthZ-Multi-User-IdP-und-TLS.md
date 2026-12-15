---
id: TASK-33
title: '[Milestone] M11 AuthN/AuthZ, Multi-User, IdP und TLS'
status: Done
assignee: []
created_date: '2026-12-14 09:40'
updated_date: '2026-12-15 04:32'
labels: []
dependencies: []
ordinal: 64000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Jede Komponente (WebUI, frontend, backend, Operator-Services, OTLP-Endpunkt) lehnt unauthentifizierte Requests ab; Service-zu-Service-Aufrufe authentifizieren sich
- [ ] #2 Autorisierung folgt einem dokumentierten Rollenmodell und wird in jeder Komponente durchgesetzt
- [ ] #3 Mehrere Nutzer arbeiten parallel; jeder sieht nur die ihm zugeordnete Historie
- [ ] #4 Ein IdP läuft im Compose-Setup; der WebUI-Login wird von ihm getragen
- [ ] #5 Lokales TLS wird mit Leaf-Zertifikaten einer eigenen Dev-CA terminiert
- [ ] #6 Alle acht Stories sind abgeschlossen und ihre Ergebnisse belegt
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 04:32
---
M11 abgeschlossen: TASK-33.9 (Abnahme) Done und gemergt (a86d0d3); Gates Judge/Devil/Review PASS. Die Haertungs-Folgearbeiten TASK-33.12 (Login-State-Cookie) und TASK-33.13 (E2E-TLS, Token-Hygiene, Admin-Heuristik, History-Reihenfolge) sind von den Gates als nicht blockierend bewertet und bleiben eigenstaendig offen.
---
<!-- COMMENTS:END -->
