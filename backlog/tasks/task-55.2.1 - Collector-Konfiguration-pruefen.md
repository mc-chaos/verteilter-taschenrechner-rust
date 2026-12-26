---
id: TASK-55.2.1
title: Collector-Konfiguration pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:10'
labels: []
dependencies: []
references:
  - services/otel/otel-collector-config.yaml
parent_task_id: TASK-55.2
type: task
ordinal: 166000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Receiver und Prozessoren und Exporter und OIDC-Auth sind gegen die Doku geprueft
- [x] #2 Limits fuer Speicher und Batch und Payload sind bewertet
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:10
---
Read-only-Pruefung der Collector-Konfiguration gegen SPECS.md Abschnitt 7 und observability.md.
Receiver: OTLP gRPC/HTTP (4317/4318) mit OIDC-Auth; PostgreSQL, Redis, Nginx (stub_status), spanmetrics - alle dokumentiert.
Prozessoren: memory_limiter (1 s, 128 MiB, Spike 32 MiB), filter/drop_healthz nur in der Trace-Pipeline, batch (5 s, 512) - exakt wie dokumentiert.
Exporter: otlp/oteltui aktiv, otlphttp/otel_mcp deaktiviert und nicht in der Pipeline.
OIDC: issuer_url, audience und issuer_ca_path ueber den Loopback-Issuer-Proxy - konsistent zum Design.
Limits: memory_limiter und batch exakt doku-konform; das 256-KiB-Payload-Limit wird am Gateway (Nginx + Frontend) erzwungen, nicht im Collector-Receiver.
Befunde:
F-01 niedrig - Overlay-Kommentar irrefuehrend: setzt auch Passwoerter und dupliziert bereits identische health_check/telemetry.metrics-Eintraege (overlay:5-24 vs config:31-42, 117-136).
F-02 niedrig - kein max_request_body_size im OTLP-HTTP-Receiver (nur Gateway-Limit).
F-03 niedrig - PostgreSQL-Receiver mit tls.insecure: true; im Doku-Soll nicht erwaehnt.
F-04 info - Debug-Exporter zeigt auf host.containers.internal (podman-spezifisch), derzeit inaktiv.
AC1 und AC2 erfuellt.
---
<!-- COMMENTS:END -->
