---
id: TASK-55.2.2
title: observability.md aktualisieren
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-18 06:49'
labels: []
dependencies: []
references:
  - docs/observability.md
parent_task_id: TASK-55.2
type: docs
ordinal: 167000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Der dokumentierte Stand entspricht der laufenden Konfiguration
- [x] #2 Offene Punkte sind als offen markiert
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: documenter
created: 2026-12-18 06:49
---
docs/observability.md im Collector-Abschnitt aktualisiert: PostgreSQL-Receiver mit tls.insecure im isolierten core_net; Runtime-Overlay setzt Laufzeit-Passwoerter und wiederholt identische health_check-/telemetry.metrics-Eintraege; 256-KiB-Limit am Gateway durchgesetzt, kein eigenes Body-Limit im Collector (offener Punkt markiert); Debug-Exporter otlphttp/otel_mcp auf host.containers.internal:4318, nicht in der Pipeline. Scoped markdownlint fuer observability.md gruen, Link-Check 370 Links/0 gebrochen. Der globale markdownlint-Lauf ist wegen eines vorbestehenden MD041 in .opencode/oh-my-opencode-slim/orchestrator_append.md rot - dafuer wurde ein eigener Task angelegt (TASK-83).
---
<!-- COMMENTS:END -->
