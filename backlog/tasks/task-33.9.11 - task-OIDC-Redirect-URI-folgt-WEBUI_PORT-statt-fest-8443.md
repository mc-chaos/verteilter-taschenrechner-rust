---
id: TASK-33.9.11
title: '[task] OIDC-Redirect-URI folgt WEBUI_PORT statt fest 8443'
status: Done
assignee: []
created_date: '2026-12-14 22:23'
updated_date: '2026-12-14 22:54'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 96000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Abnahme-Befund: Der Browser wird nach dem Login auf https://localhost:8443/login/oauth2/code/rauthy zurueckgeleitet, obwohl der Stack auf 8444 laeuft. OIDC_REDIRECT_URI/OIDC_POST_LOGOUT_REDIRECT_URI werden nirgends gesetzt; services/frontend/src/auth.rs faellt auf 8443 zurueck, Rauthy registriert aber 8444 (WEBUI_PORT). Folge: Callback schlaegt fehl, keine Session, 20 E2E-Fehler. Warden setzt beide Werte aus WEBUI_PORT (compose/stack-up), dokumentiert sie in config/env-template und haelt Tests gruen.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 22:54
---
Redirect-URI und Post-Logout-URI folgen WEBUI_PORT; authorize mit 8444 liefert 200 Login-HTML, mit 8443 400. Bats 20/20.
---
<!-- COMMENTS:END -->
