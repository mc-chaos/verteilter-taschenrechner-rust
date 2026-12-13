---
id: TASK-11.3.2.2
title: Perzentile fuer Durchlaufzeiten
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
ordinal: 39000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Durchlaufzeiten werden als Perzentile exportiert
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: warden
created: 2026-12-13 12:11
---
Warden: spanmetrics-Connector in services/otel/otel-collector-config.yaml ergaenzt. Er leitet aus den gefilterten Spans traces.span.metrics.calls und traces.span.metrics.duration (Histogramm, ms) mit expliziten Buckets 1..10000 ms ab; span.name ist ausgeschlossen, HTTP-Spans werden ueber http.request.method/http.route unterschieden. p50/p90/p95/p99 werden aus den kumulierten Buckets interpoliert; Collector 0.114.0 hat keinen Quantil-Aggregator, OTLP-Histogramme sind die native Perzentil-Grundlage. Validierung: yamllint . exit 0; podman validate Collector-Konfig exit 0; bats tests/unit exit 0.
---
<!-- COMMENTS:END -->
