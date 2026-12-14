---
id: TASK-33.8.6
title: >-
  [task] WebUI/nginx: Locations, Login-Umleitung, Historienanzeige je Rolle,
  /otlp/-Ratelimit
status: Done
assignee: []
created_date: '2026-12-14 11:57'
updated_date: '2026-12-14 15:06'
labels: []
dependencies: []
parent_task_id: TASK-33.8
ordinal: 80000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle smith/warden
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 15:06
---
WebUI/nginx umgesetzt: Rauthy-Proxy /auth/v1 (Admin 403), BFF-Pfade, OTLP-Authorization-Durchreichung mit Ratelimit, 401-Umleitung, rollenabhaengige Historie, einheitlicher 404; Bats 26/26. Offen fuer 33.8.8: exakte Rauthy-Admin-Endpunktliste gegen 0.38.3, OTLP-Pfadbenennung (/otel/v1 bleibt).
---
<!-- COMMENTS:END -->
