---
id: TASK-110.34
title: 'Collector/OIDC: OTel-Collector-Konfiguration und Observability-Infra (Warden)'
status: To Do
assignee: []
created_date: '2026-12-29T01:39:56Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.32
references:
  - docs/SPECS.md
  - docs/observability.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 262000
workflow_history:
  - at: '2026-12-29T01:39:56Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: warden. Schreibbereich: services/otel/ (Collector-Config/Overlay). Konfiguriert den Collector mit OIDC-Auth fuer OTLP; Receivern PostgreSQL/Redis/Nginx/statsd; memory_limiter; batch; filter/drop_healthz; Export an oteltui; Debug-Exporter standardmässig aus; Reload/Toggle. Keine Host-Ports; Leaf-Metriken. Testart: collector_config; observability_signals Bats.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OTel-Collector nutzt OIDC-Auth fuer OTLP
- [ ] #2 Receiver für PostgreSQL/Redis/Nginx/statsd sind konfiguriert
- [ ] #3 memory_limiter; batch und filter/drop_healthz sind aktiv; Export an oteltui erfolgt
- [ ] #4 Keine Host-Ports; Leaf-Metriken sind konfiguriert
<!-- AC:END -->
