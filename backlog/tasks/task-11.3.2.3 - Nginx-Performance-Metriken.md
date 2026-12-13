---
id: TASK-11.3.2.3
title: Nginx-Performance-Metriken
status: Done
assignee: []
created_date: '2026-12-13 11:50'
updated_date: '2026-12-13 12:11'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/observability.md
modified_files:
  - services/otel/otel-collector-config.yaml
parent_task_id: TASK-11.3.2
type: feature
ordinal: 40000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Nginx liefert Performance-Metriken an den Collector
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: warden
created: 2026-12-13 12:11
---
Warden: Nginx-Performance-Metriken kommen aus den Nginx-Spans ueber spanmetrics (service.name=calculator-webui-nginx): Request-Rate, Fehlerrate und Latenz-Perzentile. Das geladene ngx_otel_module unterstuetzt nur Tracing (otel_exporter/otel_trace*), keinen Metrik-Exporter; das Image hat --with-http_stub_status_module. Fuer Verbindungs-/Request-Zaehler fehlen zwei Smith-Aenderungen: (1) services/webui/nginx.conf: location = /nginx_status { stub_status; access_log off; allow <Collector>; deny all; }, (2) Collector-Erreichbarkeit der WebUI (WebUI nur edge_net, Collector nur core_net). Der nginx-Receiver ist deshalb in der Konfiguration dokumentiert, aber nicht aktiv. Validierung: yamllint . exit 0; podman validate Collector-Konfig exit 0; bats tests/unit exit 0.
---
<!-- COMMENTS:END -->
