---
id: TASK-95
title: 'Orchestrator: backlog, scripts/backlog.sh und git log freigeben'
status: To Do
assignee: []
created_date: '2026-12-26T02:41:28Z'
updated_date: '2026-12-26T02:54:12Z'
field_updated_at:
  content: '2026-12-26T02:54:12.584Z'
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

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-26T02:54:12Z

---

Test-Gate PASS (Validator). Worktree M13/task-95-orchestrator-backlog, HEAD 8ecdf4a, Arbeitsbaum vor Lauf sauber. Befehle und Exit-Status: scripts/cargo.sh fmt --all -- --check -> 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings -> 0; scripts/cargo.sh test --workspace -> 0 (52 Tests bestanden); scripts/cargo.sh test --manifest-path tests/Cargo.toml -> 0 (alle Suites ok, 1 ignoriert); shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> 0; yamllint . -> 0; bats tests/unit -> 0 (163 ok, 0 not ok); markdownlint AGENTS.md README.md CHANGELOG.md docs -> 0; python3 scripts/check-relative-links.py -> 0 (380 Links geprueft, 0 gebrochen); scripts/doctor.sh -> 0 (Projektbasis gesund). Wrapper: scripts/backlog.sh task list --plain -> 0 (53 Zeilen, enthaelt Task-Liste). Keine roten Checks, keine Infrastrukturwiederholung noetig. Logs: /tmp/opencode/task95-*.log.

---
<!-- COMMENTS:END -->
