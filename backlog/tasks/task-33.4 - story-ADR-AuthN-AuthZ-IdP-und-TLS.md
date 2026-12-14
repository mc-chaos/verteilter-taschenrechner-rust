---
id: TASK-33.4
title: '[story] ADR: AuthN/AuthZ, IdP und TLS'
status: Done
assignee: []
created_date: '2026-12-14 09:41'
updated_date: '2026-12-14 11:38'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 68000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ist-Zustand: keine Auth, globale Historie, kein TLS. Auf Basis der PDR-Entscheidungen werden technische Architekturentscheidungen fuer Token-/Session-Strategie, Service-zu-Service-Auth, TLS mit step-ca und Schema-Migration festgehalten.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Token-/Session-Strategie, Service-zu-Service-Auth, step-ca-TLS, Schema-Migrationsweg entschieden
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 11:38
---
ADR-002 geschrieben: Rauthy, BFF/PKCE-Session, Token-Validierung je Komponente, client_credentials intern, OIDC am Collector, step-ca-TLS, owner_sub/status-Schema, Migrationsweg, Anzeige/Retention.
---
<!-- COMMENTS:END -->
