---
id: TASK-33.8
title: '[story] Implementierung: Auth in allen Komponenten, IdP, step-ca, Schema'
status: Done
assignee: []
created_date: '2026-12-14 09:41'
updated_date: '2026-12-14 15:36'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 72000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ist-Zustand: keine Auth, globale Historie, kein TLS. Umsetzung der genehmigten ADRs/SPEC: AuthN/AuthZ in WebUI, frontend, backend, Operator-Services und OTLP-Endpunkt; IdP- und step-ca-Integration im Compose; Schema-Migration fuer per-User-Historie (C1/C4).
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 15:36
---
Alle acht Subtasks (33.8.1-33.8.8) umgesetzt und gemergt; finale Pruefkette gruen (bats 128/128, cargo fmt/clippy/test, shellcheck, yamllint, markdownlint, Links, doctor). Abnahme der laufenden Anwendung in 33.9.
---
<!-- COMMENTS:END -->
