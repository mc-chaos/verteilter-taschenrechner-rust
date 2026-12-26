---
id: TASK-95
title: 'Orchestrator: backlog, scripts/backlog.sh und git log freigeben'
status: To Do
assignee: []
created_date: '2026-12-26T02:41:28Z'
labels: []
dependencies: []
priority: medium
ordinal: 216000
workflow_history:
  - at: '2026-12-26T02:41:29Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Auftrag des Menschen via Workroot (2026-12-26): Orchestrator darf backlog, scripts/backlog.sh und git log nutzen; Schreibhoheit erweitert sich auf backlog/**. Betroffene Muster in opencode.jsonc (backlog *, *backlog.sh*, git log*), Wrapper scripts/backlog.sh, Rollen-Hook 060-role-write-scope (Role: orchestrator darf backlog/), AGENTS.md und Docs nachziehen. Rueckmeldung an opencode-slim-test ueber den Agent-Bus.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 opencode.jsonc erlaubt dem Orchestrator backlog, scripts/backlog.sh und git log (bash/shell: * bleibt deny)
- [ ] #2 scripts/backlog.sh existiert mit Pflicht-Header und fuehrt die Backlog-CLI in der Git-Wurzel aus
- [ ] #3 Rollen-Hook 060-role-write-scope erlaubt Role: orchestrator backlog/; Tests in tests/unit/role_write_scope.bats angepasst und gruen
- [ ] #4 AGENTS.md und betroffene Docs beschreiben die neuen Orchestrator-Rechte konsistent
- [ ] #5 Alle lokalen Checks gruen
- [ ] #6 Rueckmeldung an opencode-slim-test per Agent-Bus gesendet
<!-- AC:END -->
