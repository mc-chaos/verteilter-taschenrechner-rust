---
id: TASK-110.30
title: 'Compose/Redis: haerterte Compose-Topologie und Stack-Skripte anlegen (Warden)'
status: To Do
assignee: []
created_date: '2026-12-29T01:39:24Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.29
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 258000
workflow_history:
  - at: '2026-12-29T01:39:25Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: warden. Schreibbereich: podman-compose.yml und App-Skripte in scripts/. Erstellt den vollstaendigen gehaerteten Compose-Stack mit allen Diensten inklusive Redis-ACL, Netze (edge_net; core_net; metrics_net; auth_net), Volumes, Healthchecks, Pins, Haertung, nur WebUI-Host-Port 8140; Stack-Skripte stack-up/stack-down mit Fail-fast und projektlokalen Temp-Pfaden. Keine Secrets im Repository; Secrets nur per Env. Testart: shellcheck; bats compose_*; stack_up.* (Governance-Testpaare).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compose-Topologie umfasst alle Dienste inkl. Redis-ACL und die Netze edge_net; core_net; metrics_net; auth_net
- [ ] #2 Volumes; Healthchecks; Pins und Haertung sind umgesetzt; nur WebUI-Host-Port 8140 ist exponiert
- [ ] #3 Stack-Skripte mit Fail-fast und projektlokalen Temp-Pfaden existieren und enthalten keine Secrets
- [ ] #4 shellcheck und die zugehoerigen Compose/Stack-Bats sind gruen
<!-- AC:END -->
