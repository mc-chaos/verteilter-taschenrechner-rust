---
id: TASK-110.32
title: 'Auth/IdP: Rauthy, step-ca und Issuer-Proxy einrichten (Warden)'
status: To Do
assignee: []
created_date: '2026-12-29T01:39:42Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.30
references:
  - docs/SPECS.md
  - docs/design-auth.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 260000
workflow_history:
  - at: '2026-12-29T01:39:43Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: warden. Schreibbereich: podman-compose.yml; scripts/rauthy-bootstrap.sh; services/otel/issuer-proxy.conf; config/. Richtet Rauthy 0.38.3; step-ca und den idempotenten Bootstrap (Rollen/User/Clients/Secrets aus Env) ein; OIDC-Discovery-Proxy; Netze/Volumes; Admin-Pfad-Sperre. Keine Secrets versioniert; Seed idempotent. Testart: rauthy_bootstrap Bats (ggf. angepasst); keine Secrets im Repo.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rauthy 0.38.3; step-ca und Issuer-Proxy sind eingerichtet
- [ ] #2 Bootstrap ist idempotent und bezieht Rollen/User/Clients/Secrets aus Env
- [ ] #3 OIDC-Discovery-Proxy; Netze/Volumes und Admin-Pfad-Sperre existieren
- [ ] #4 Keine Secrets im Repository; Seed ist idempotent
<!-- AC:END -->
