---
id: TASK-33.12
title: '[task] Login-State an Browser-Cookie binden (CSRF)'
status: Done
assignee: []
created_date: '2026-12-15 04:26'
updated_date: '2026-12-15 05:03'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 97000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Devil/Review-Befund N2: Der OIDC-state liegt in einer globalen In-Memory-Map (services/frontend/src/session.rs:395-417) und wird im Callback ohne Bindung an den initiierenden Browser konsumiert (services/frontend/src/auth.rs:1003,1044). Login-CSRF/Session-Fixation moeglich. Vor Mehrbenutzer- oder exponierter Nutzung zwingend: state zusaetzlich in einem kurzlebigen HttpOnly-Cookie fuehren und im Callback vergleichen (RFC 9700).
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 05:03
---
State an HttpOnly-Cookie calc_login_state gebunden, im Callback verglichen und gelöscht; PendingLogin erst nach Vergleich konsumiert. Testcrate 29/29, Workspace gruen.
---
<!-- COMMENTS:END -->
