---
id: TASK-33.13
title: >-
  [task] M11-Haertung: E2E-TLS, Token-Hygiene, Admin-Heuristik,
  History-Reihenfolge
status: Done
assignee: []
created_date: '2026-12-15 04:26'
updated_date: '2026-12-15 06:23'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 98000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Folgeauflagen aus den M11-Gates: M2 Playwright ignoreHTTPSErrors durch NODE_EXTRA_CA_CERTS ersetzen; R1 nosniff fuer /otel und /healthz; N4 Token-Hygiene (id_token nicht in Query/Logs); N5 Admin-Pfad-Heuristik gegen Rauthy 0.38.3 verifizieren; N6 Admin-History: Timeout-Filter vor dem Ranking (services/db/queries/history_admin.sql:15-26).
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 05:21
---
M2 TLS-Test strikt via Dev-CA, R1 nosniff, N4 Query-freies Auth-Logging, N5 fail-closed IdP-Allowlist, N6 Timeout-Filter vor Ranking (SQL und Frontend-Query). Volle Pruefkette gruen.
---

author: paladin
created: 2026-12-15 06:23
---
Devil-Abschlussvotum nach TASK-33.16 (ausgeführt von fast-generic für paladin): PASS. R1 behoben (nginx.conf:122 otel_trace off in Admin-403, Bats 305-317 über alle vier Auth-Locations), H1 behoben (Bats 319-346: Map-Wert 0 -> return 403 gekoppelt), R2 behoben (security.md:64-91 N5-Tabelle und otp_resend-Bewertung; fine-concept-auth.md und design-auth.md auf verifiziert). Nicht blockierend: otp_resend ohne Rate-Limit (dokumentiertes Restrisiko), H1 ist statischer Kopplungstest.
---
<!-- COMMENTS:END -->
