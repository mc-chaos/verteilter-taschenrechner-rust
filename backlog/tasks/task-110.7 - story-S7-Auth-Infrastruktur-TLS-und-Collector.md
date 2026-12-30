---
id: TASK-110.7
title: '[story] S7 Auth-Infrastruktur, TLS und Collector'
status: To Do
assignee: []
created_date: '2026-12-29T01:22:28Z'
labels: []
milestone: m-1
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: task
ordinal: 235000
workflow_history:
  - at: '2026-12-29T01:22:29Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ergebnis: Rauthy, step-ca und Issuer-Proxy sind eingerichtet; WebUI erhaelt TLS-Leaf mit Renewal; OTel-Collector mit OIDC, Receivern, Filtern und Export an oteltui ist konfiguriert. Enthaelt Tasks TASK-110.32 bis TASK-110.34.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 IdP, step-ca, TLS-Renewal und Collector erfuellen SPECS und Tests
- [ ] #2 Keine Secrets im Repository und keine unnoetigen Host-Ports
<!-- AC:END -->
