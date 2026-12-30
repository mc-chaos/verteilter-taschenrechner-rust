---
id: TASK-110.24
title: 'Frontend/BFF: OIDC; Rollen und per-User-Historie implementieren (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:50Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.23
references:
  - docs/SPECS.md
  - docs/pdr-0002-auth-rollen-und-per-user-historie.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 252000
workflow_history:
  - at: '2026-12-29T01:23:51Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: services/frontend/. Implementiert OIDC-Login/Callback/Logout; HttpOnly/Secure/SameSite-Cookies; Token-Exchange; Rollenpruefung mit owner=sub; per-User-Historie aus PostgreSQL; GET /api/results/{id} mit einheitlichem 404 ohne Existenzoffenbarung; Timeout-Sichtbarkeit und Fehlerpfade. Macht die zugehoerigen Tests aus TASK-110.22 gruen ohne Testdateien zu aendern. Testart: cargo fmt/clippy/test.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Login; Callback und Logout gegen OIDC sind implementiert und Cookies sind HttpOnly; Secure und SameSite
- [ ] #2 Token-Exchange und Rollenpruefung mit owner=sub sind umgesetzt
- [ ] #3 per-User-Historie liefert nur eigene Eintraege und GET /api/results/{id} antwortet einheitlich 404
- [ ] #4 Timeout-Sichtbarkeit und Fehlerpfade sind umgesetzt und Tests sind gruen
<!-- AC:END -->
