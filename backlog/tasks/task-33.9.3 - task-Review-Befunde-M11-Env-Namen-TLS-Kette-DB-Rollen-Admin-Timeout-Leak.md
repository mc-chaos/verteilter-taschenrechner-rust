---
id: TASK-33.9.3
title: '[task] Review-Befunde M11: Env-Namen, TLS-Kette, DB-Rollen, Admin-Timeout-Leak'
status: To Do
assignee: []
created_date: '2026-12-14 17:34'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 86000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Security-Review (paladin): B1 Frontend-Env-Namen in Compose passen nicht zum Code (OIDC_CLIENT_ID_BFF usw.); B2 TLS-Kette zu Rauthy nicht geschlossen (CA-Root-Verteilung, Rauthy self-signed statt step-ca-Leaf, interne Endpunkt-URLs, OIDC_CA_CERT_PATH); M1 Admin-Historie filtert fremde timeout-Eintraege nicht; M2 Apps verbinden als Superuser statt DB_FRONTEND_USER/DB_BACKEND_USER; M3 Rollen in Session veralten; M4 Token-Exchange-Ergebnis ungeprueft; M5 OTLP-Produzenten ohne Collector-Token; N4 interne DB-Fehlertexte; N5 JWKS-Timeout; N7 Debug leakt Tokens; N9 Introspektions-sub optional. Naechste Schritte: warden- und smith-Lanes, Prover-Tests, Stack-Abnahme.
<!-- SECTION:DESCRIPTION:END -->
