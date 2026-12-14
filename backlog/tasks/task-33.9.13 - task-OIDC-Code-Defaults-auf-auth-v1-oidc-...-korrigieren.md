---
id: TASK-33.9.13
title: '[task] OIDC-Code-Defaults auf /auth/v1/oidc/... korrigieren'
status: To Do
assignee: []
created_date: '2026-12-14 22:50'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 96000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Warden-Befund aus TASK-33.9.12: services/frontend/src/auth.rs und services/backend/src/config.rs fallen ohne Env auf authorize/token/introspect/logout unter /auth/v1/ zurueck. Rauthy 0.38 nutzt /auth/v1/oidc/... (Discovery). Smith korrigiert die Defaults, ohne bestehende Tests zu aendern.
<!-- SECTION:DESCRIPTION:END -->
