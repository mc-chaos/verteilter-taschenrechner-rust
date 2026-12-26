---
id: TASK-96
title: proto/ der Rolle smith zuordnen
status: To Do
assignee: []
created_date: '2026-12-26T03:26:27Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 217000
workflow_history:
  - at: '2026-12-26T03:26:27Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der gRPC-Protobuf-Vertrag liegt laut docs/SPECS.md Abschnitt 4 und docs/adr-0003-grpc-backend.md unter proto/calculator.proto. Die Rolle smith darf proto/ bisher nicht schreiben (Hook .githooks/hooks/commit-msg/060-role-write-scope, .opencode/oh-my-opencode-slim.json, AGENTS.md, docs/workflow.md); TASK-87 ist dadurch blockiert. Diese Aufgabe erweitert die Schreibhoheit der Rolle smith um proto/ und gleicht Hook, Host-Permissions, Regeln, Doku und Tests an.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rollen-Hook 060-role-write-scope erlaubt der Rolle smith Pfade unter proto/ (nur mit Slash); andere Rollen unveraendert
- [ ] #2 Host-Permissions (.opencode/oh-my-opencode-slim.json) erlauben smith edit und write unter proto/** und worktrees/**/proto/**; uebrige Pfade unveraendert
- [ ] #3 AGENTS.md und docs/workflow.md Abschnitt 7 fuehren proto/ bei der Rolle smith
- [ ] #4 Tests (bats) decken die neuen Rechte und Gegenproben ab
- [ ] #5 Alle verbindlichen lokalen Pruefungen sind gruen
<!-- AC:END -->
