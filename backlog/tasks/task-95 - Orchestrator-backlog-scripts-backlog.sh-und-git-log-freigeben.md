---
id: TASK-95
title: 'Orchestrator: backlog, scripts/backlog.sh und git log freigeben'
status: To Do
assignee: []
created_date: '2026-12-26T02:41:28Z'
updated_date: '2026-12-26T03:05:55Z'
field_updated_at:
  content: '2026-12-26T03:05:55.891Z'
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

author: validator
created: 2026-12-26T03:01:33Z

---

Test-Gate PASS (Validator, Wiederholung). Worktree M13/task-95-orchestrator-backlog, HEAD 38a4fd7, Arbeitsbaum vor Lauf sauber. Befehle und Exit-Status: scripts/cargo.sh fmt --all -- --check -> 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings -> 0; scripts/cargo.sh test --workspace -> 0 (52 Tests bestanden, 0 failed); scripts/cargo.sh test --manifest-path tests/Cargo.toml -> 0 (alle Suites ok, 0 failed, 1 ignoriert); shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> 0; yamllint . -> 0; bats tests/unit -> 0 (166 ok, 0 not ok); markdownlint AGENTS.md README.md CHANGELOG.md docs -> 0; python3 scripts/check-relative-links.py -> 0 (380 Links geprueft, 0 gebrochen); scripts/doctor.sh -> 0 (Projektbasis gesund); scripts/backlog.sh task list --plain -> 0 (53 Zeilen, Task-Liste enthalten). Keine roten Checks, keine Infrastrukturwiederholung noetig. Logs: /tmp/opencode/task95n-*.log.

---

author: validator
created: 2026-12-26T03:05:27Z

---

Test-Gate PASS (Validator, HEAD 799e2d3). Worktree M13/task-95-orchestrator-backlog, HEAD 799e2d3, Arbeitsbaum vor Lauf nur mit uncommittetem Task-95-Votum. Befehle und Exit-Status: scripts/cargo.sh fmt --all -- --check -> 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings -> 0; scripts/cargo.sh test --workspace -> 0 (52 bestanden, 0 failed); scripts/cargo.sh test --manifest-path tests/Cargo.toml -> 0 (alle Suites ok, 0 failed, 1 ignoriert); shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> 0; yamllint . -> 0; bats tests/unit -> 0 (166 ok, 0 not ok; TASK-95-Plugin-Checks ok 83-85 und 113-115); markdownlint AGENTS.md README.md CHANGELOG.md docs -> 0; python3 scripts/check-relative-links.py -> 0 (380 Links geprueft, 0 gebrochen); scripts/doctor.sh -> 0 (Projektbasis gesund); scripts/backlog.sh task list --plain -> 0 (53 Zeilen). Keine roten Checks, keine Infrastrukturwiederholung noetig. Logs: /tmp/opencode/task95m-*.log.

---

author: paladin
created: 2026-12-26T03:05:55Z

---

Votum: PASS (Devil/Review)

Must-Fix geprüft und sauber geschlossen.

- **Must-Fix geschlossen:** `.opencode/oh-my-opencode-slim.json:919-921` (bash) und `:926-928` (shell) setzen jetzt `"backlog *"`, `"*backlog.sh*"`, `"git log*"`, `"*codemap.mjs*"` mit `"*": "deny"` — verankert und deckungsgleich mit `opencode.jsonc:118-121/125-128` und `AGENTS.md:239-240`. Kein führendes `*` mehr.
- **Tests decken die Abweichung ab:** `tests/unit/orchestrator_permissions.bats:275-285` (bash) und `:288-296` (shell) prüfen die verankerten Muster als Soll und die unverankerten Formen `"*backlog *"`/`"*git log*"` sowie `"*git *"` explizit als **absent** — damit ist die Regression künftig gefangen.
- **Keine neue Inkonsistenz:** opencode.jsonc, Plugin-Config, AGENTS.md und Tests sind jetzt für bash/shell deckungsgleich.

**Nicht blockierend (unverändert, außerhalb TASK-95):**
- Plugin-Config `edit`/`write`/`apply_patch` (`:897-916`) erlauben dem Orchestrator weiterhin keine Codemap-Dateien (`.slim/codemap.json`, `codemap.md`, `*/codemap.md`), während `opencode.jsonc:86-114` sie erlaubt — vorbestehend und als „unveraendert" deklariert; spätere Aufgabe angleichen.
- Beschreibungsstring `:887` („Schreibt ausschließlich AGENTS.md, sonst keine Datei") ist nach der Backlog-Freigabe kosmetisch überholt; die Permission-Config ist maßgeblich.

Damit sind alle Must-Fix- und Should-Fix-Punkte aus meinen Vorrunden geschlossen.

---
<!-- COMMENTS:END -->
