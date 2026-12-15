---
id: TASK-33.15
title: '[task] 33.13-Auflagen: nginx-Tests, TLS-Guard, OTel-Auth-Pfade'
status: To Do
assignee: []
created_date: '2026-12-15 05:39'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 100000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Aus Devil/Review zu TASK-33.13: (1) Bats-Tests fuer die fail-closed Allowlist (default 0, erlaubter Login-Pfad, /auth/v1/admin/... und /auth/v1/users -> 403); (2) webui_nginx.bats Admin-Test prueft Meldungstext statt Match; (3) Tests fuer auth_no_query an den vier Auth-Locations und nosniff je /otel und /healthz; (4) tls.spec.ts muss bei http-Basis sichtbar skippen/fehlschlagen statt vakuum-gruen; (5) otel_trace off fuer /auth/-Pfade oder Beleg, dass keine Query-Attribute exportiert werden, $http_referer aus dem Auth-Log-Format entfernen; (6) N5-Verifikation gegen Rauthy 0.38.3 dokumentieren und otp_resend-Missbrauch bewerten; (7) bats-Timeout-Test so ergaenzen, dass er alte/neue Ranking-Reihenfolge wirklich unterscheidet.
<!-- SECTION:DESCRIPTION:END -->
