---
id: TASK-33.13
title: >-
  [task] M11-Haertung: E2E-TLS, Token-Hygiene, Admin-Heuristik,
  History-Reihenfolge
status: In Progress
assignee: []
created_date: '2026-12-15 04:26'
updated_date: '2026-12-15 04:45'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 98000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Folgeauflagen aus den M11-Gates: M2 Playwright ignoreHTTPSErrors durch NODE_EXTRA_CA_CERTS ersetzen; R1 nosniff fuer /otel und /healthz; N4 Token-Hygiene (id_token nicht in Query/Logs); N5 Admin-Pfad-Heuristik gegen Rauthy 0.38.3 verifizieren; N6 Admin-History: Timeout-Filter vor dem Ranking (services/db/queries/history_admin.sql:15-26).
<!-- SECTION:DESCRIPTION:END -->
