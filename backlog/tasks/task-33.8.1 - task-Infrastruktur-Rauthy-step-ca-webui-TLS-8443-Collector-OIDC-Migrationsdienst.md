---
id: TASK-33.8.1
title: >-
  [task] Infrastruktur: Rauthy, step-ca, webui-TLS 8443, Collector-OIDC,
  Migrationsdienst
status: Done
assignee: []
created_date: '2026-12-14 11:57'
updated_date: '2026-12-14 12:37'
labels: []
dependencies: []
parent_task_id: TASK-33.8
ordinal: 75000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle warden
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 12:16
---
Infrastruktur-Grundlagen umgesetzt: Rauthy-/step-ca-Dienste, Collector-OIDC, Migrationsdienst, Env-Namen, Stack-Skripte. webui-TLS/nginx/Containerfile folgt in Smith-Lane (services/webui gehoert zur Smith-Rolle).
---

author: orchestrator
created: 2026-12-14 12:34
---
WebUI-Teil umgesetzt: nginx terminiert TLS auf 8443, step 0.31.0 im Image, Renewal via step ca renew --daemon --exec 'nginx -s reload'; Bats-Test auf 8443 nachgezogen (10/10). Offen fuer 33.8.8: nginx_certs-Volume-Schreibrechte fuer uid 101, Semantik STEP_CA_PROVISIONER_PASSWORD.
---

author: orchestrator
created: 2026-12-14 12:37
---
Beide Teile gemergt (Infra 6fdf619, WebUI 2a072a9). Verbleibende Punkte werden in 33.8.8 verifiziert: nginx_certs-Volume-Schreibrechte fuer uid 101, Semantik STEP_CA_PROVISIONER_PASSWORD, Rauthy-TLS/DB/Encryption-Variablen.
---
<!-- COMMENTS:END -->
