---
id: TASK-51.2.2
title: Architekturdoku korrigieren
status: Done
assignee: []
created_date: '2026-12-17 20:36'
updated_date: '2026-12-18 07:01'
labels: []
dependencies: []
references:
  - docs/architecture.md
parent_task_id: TASK-51.2
type: docs
ordinal: 149000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 architecture.md und architecture-diagrams.md und data-flow.md entsprechen dem bestaetigten Ist-Stand
- [x] #2 Jede Korrektur verweist auf den ausloesenden Befund
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: documenter
created: 2026-12-18 07:01
---
docs/architecture.md und docs/data-flow.md nachgezogen: issuer-proxy als Komponente (TCP-Passthrough auf Loopback nach rauthy:8443, Netze auth_net/core_net/metrics_net mit Alias otel-collector, Collector per network_mode) und die OTLP-Kette (Nginx reicht Authorization nur durch; Gateway-Pfade sessiongeschuetzt mit 401; Collector-Receiver pruefen per OIDC mit Audience otlp-collector; ungueltige Telemetrie wird verworfen). WEBUI_PORT: Container-Port fest 8443, lokaler Host-Port ist Konfiguration. Scoped markdownlint und Link-Check gruen; Merge nach main.
---
<!-- COMMENTS:END -->
