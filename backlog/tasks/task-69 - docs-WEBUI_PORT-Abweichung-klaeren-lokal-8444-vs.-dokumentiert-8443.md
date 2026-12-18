---
id: TASK-69
title: 'docs: WEBUI_PORT-Abweichung klaeren (lokal 8444 vs. dokumentiert 8443)'
status: Done
assignee: []
created_date: '2026-12-17 21:15'
updated_date: '2026-12-18 14:08'
labels: []
dependencies: []
references:
  - docs/architecture.md
type: docs
ordinal: 190000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Doku oder lokale Konfiguration ist angeglichen
- [x] #2 Der Standardwert 8443 bleibt als solcher erkennbar
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-18 14:08
---
Geprueft: Die Doku nennt durchgehend den Standard-Host-Port 8443 und beschreibt WEBUI_PORT als konfigurierbar aus config/local-secrets.conf (docs/architecture.md:104; README). Der lokale Wert 8444 ist reine Lokalkonfiguration (Port-Konfliktvermeidung) und keine Fehlbeschreibung. Der Container-Port bleibt fest 8443. Hinweis: der Kommentar in podman-compose.yml nennt an einer Stelle hart 127.0.0.1:8444 statt ${WEBUI_PORT} - das ist ein separater, kleiner Warden-Punkt, kein Doku-Fehler.
---
<!-- COMMENTS:END -->
