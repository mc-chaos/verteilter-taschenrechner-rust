---
id: TASK-91
title: WebUI-Port auf 8140 umstellen
status: To Do
assignee: []
created_date: '2026-12-21 20:28'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
  - README.md
type: chore
ordinal: 212000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der WebUI-Port wird von 8443/8444 auf 8140 umgestellt. Der Port-Block 8140-8149 wird bestaetigt; config/, podman-compose.yml, nginx, Playwright-baseURL sowie README/docs werden nachgezogen. Der TLS-Endpunkt bleibt Pflicht (HTTPS). Bezug: docs/SPECS.md Abschnitt 6 und Abschnitt 8.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Port-Block 8140-8149 ist bestaetigt und dokumentiert
- [ ] #2 config/ ist auf Port 8140 umgestellt
- [ ] #3 podman-compose.yml ist auf Port 8140 umgestellt
- [ ] #4 nginx-Konfiguration ist auf Port 8140 umgestellt
- [ ] #5 Playwright-baseURL ist auf Port 8140 umgestellt
- [ ] #6 README und docs sind von 8443/8444 auf 8140 nachgezogen
- [ ] #7 TLS-Endpunkt bleibt Pflicht (HTTPS)
- [ ] #8 Alle lokalen Checks sind gruen
<!-- AC:END -->
