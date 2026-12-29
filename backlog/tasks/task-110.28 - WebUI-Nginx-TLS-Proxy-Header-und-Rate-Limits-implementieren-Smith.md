---
id: TASK-110.28
title: 'WebUI/Nginx: TLS; Proxy; Header und Rate-Limits implementieren (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:24:07Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.26
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 256000
workflow_history:
  - at: '2026-12-29T01:24:07Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: services/webui/ (Nginx-Konfiguration; Sicherheitsheader). Implementiert TLS auf Port 8140; internen Port 8080 nur fuer stub_status; Proxy fuer /api/; /auth/v1/ mit Allowlist und Admin-403; /otel/v1/*; /healthz; CSP je Location; Rate-Limits; Weiterleitung der OTLP-Header und Trace-Meta-Ersetzung. Macht die Nginx-Tests aus TASK-110.26 gruen ohne Testdateien zu aendern. Testart: bats tests/unit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Nginx terminiert TLS auf 8140 und der interne Port 8080 liefert nur stub_status
- [ ] #2 Proxy-Routen fuer /api/ und /auth/v1/ mit Allowlist und Admin-403 sowie /otel/v1/* und /healthz sind umgesetzt
- [ ] #3 CSP je Location; Rate-Limits; OTLP-Header-Durchreichung und Trace-Meta-Ersetzung sind umgesetzt
- [ ] #4 WebUI-Nginx-bats sind gruen
<!-- AC:END -->
