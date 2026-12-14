---
id: TASK-33.8.4
title: '[task] Backend: Token-Validierung, owner=sub, Status, Retention'
status: Done
assignee: []
created_date: '2026-12-14 11:57'
updated_date: '2026-12-14 14:32'
labels: []
dependencies: []
parent_task_id: TASK-33.8
ordinal: 78000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle smith
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 14:32
---
Backend-Auth umgesetzt: JWT-Validierung (aud=backend, typ at+jwt, iss, exp, JWKS), owner=sub, Status done|error|timeout, Retention; auth.rs-Unittests + 7 Integrationstests (tests/tests/backend_auth.rs). Cargo.lock in dieser Welle von der Backend-Lane verantwortet; Frontend-Lane regeneriert nach dem Merge. Offen fuer 33.8.8: Rauthy-Claim-Details, tests/Cargo.lock-Pflege.
---
<!-- COMMENTS:END -->
