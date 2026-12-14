---
id: TASK-33.9.12
title: '[task] OIDC-Endpunktpfade korrigieren (/auth/v1/oidc/...)'
status: Done
assignee: []
created_date: '2026-12-14 22:24'
updated_date: '2026-12-14 23:09'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 96000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Abnahme-Befund: podman-compose.yml setzt OIDC_TOKEN_URL=<rauthy>/auth/v1/token und OIDC_INTROSPECTION_URL=<rauthy>/auth/v1/introspect (frontend Zeilen ~131-132, backend ~198-199). Rauthy 0.38 per Discovery: token_endpoint /auth/v1/oidc/token, authorization /auth/v1/oidc/authorize, end_session /auth/v1/oidc/logout. Folge: HTTP 405 beim Tokenabruf, failed_spans=11. Warden korrigiert alle OIDC-Pfade, prueft authorize/introspection via Discovery, passt Tests an und belegt den Fix am laufenden Stack.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 23:09
---
Alle vier OIDC-Endpunkte (authorize/token/introspect/logout) fuer frontend und backend auf /auth/v1/oidc/... gesetzt, stille 8443-Fallbacks entfernt; Redirect-URIs aus WEBUI_PORT (Konflikt mit 33.9.11 aufgeloest). authorize 200 Login-HTML, Token-Endpunkt erreichbar. db_init_runtime-Login-Race gehaertet; bats 132/132.
---
<!-- COMMENTS:END -->
