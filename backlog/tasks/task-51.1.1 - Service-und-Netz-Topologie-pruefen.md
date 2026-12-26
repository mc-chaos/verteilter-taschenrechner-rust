---
id: TASK-51.1.1
title: Service- und Netz-Topologie pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:36'
updated_date: '2026-12-17 20:49'
labels: []
dependencies: []
references:
  - docs/architecture.md
parent_task_id: TASK-51.1
type: task
ordinal: 146000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Ist-Ports und Netze je Dienst tabelliert
- [x] #2 Jede Abweichung zu SPECS.md Abschnitt 6 nennt Datei und Zeile
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 20:49
---
Read-only-Analyse der Service- und Netz-Topologie gegen podman-compose.yml und SPECS.md Abschnitt 6.
Tabelle je Dienst (interner Port / Host-Port / Netze / depends_on / Healthcheck) wurde erstellt.
Befund F1 (mittel): WEBUI_PORT steht in config/local-secrets.conf:2 auf 8444, dokumentiert sind 8443 (podman-compose.yml:73 `${WEBUI_PORT:-8443}:8443`; docs/architecture.md:104; docs/SPECS.md:421-424). Empfehlung: Port auf 8443 setzen oder Doku anpassen.
Geprueft und OK: Netzzuordnungen deckungsgleich (edge_net nur webui+frontend; core_net frontend+backend+db+mq+collector+oteltui; metrics_net intern nur webui+collector; auth_net ohne Host-Port). Interne Ports 8000, 8001, 5432, 6379, 4317, 4318, 13133, 8888 stimmen. Nur webui bindet einen Loopback-Host-Port.
Nicht geprueft: Runtime-Verhalten, Healthcheck-Reaktion, Container-Konnektivitaet, OIDC-Flow.
AC1 und AC2 erfuellt.
---
<!-- COMMENTS:END -->
