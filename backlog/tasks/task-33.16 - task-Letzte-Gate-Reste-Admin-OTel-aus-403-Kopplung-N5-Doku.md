---
id: TASK-33.16
title: '[task] Letzte Gate-Reste: Admin-OTel aus, 403-Kopplung, N5-Doku'
status: Done
assignee: []
created_date: '2026-12-15 06:08'
updated_date: '2026-12-15 06:19'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 101000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Devil-Nachpruefung zu TASK-33.13: (R1) otel_trace off fehlt in der Admin-403-Location (services/webui/nginx.conf:119-124) plus Bats-Test ueber alle Auth-Locations; (H1) Test, dass Map-Wert 0 in der /auth/v1/-Location wirklich 403 liefert; (R2) N5-Verifikationstabelle und otp_resend-Bewertung gegen Rauthy 0.38.3 als Repo-Doku (docs/security.md bzw. docs/fine-concept-auth.md) festhalten.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 06:19
---
Admin-OTel aus, Map-0-zu-403-Kopplung getestet, N5-Tabelle und otp_resend-Bewertung dokumentiert. Volle Kette gruen.
---
<!-- COMMENTS:END -->
