---
id: TASK-95
title: 'Orchestrator: backlog, scripts/backlog.sh und git log freigeben'
status: Done
assignee: []
created_date: '2026-12-26T02:41:28Z'
updated_date: '2026-12-26T03:19:22Z'
field_updated_at:
  content: '2026-12-26T03:19:22.575Z'
  status: '2026-12-26T03:19:22.575Z'
labels: []
dependencies: []
priority: medium
ordinal: 216000
workflow_history:
  - at: '2026-12-26T02:41:29Z'
    status: To Do
  - at: '2026-12-26T03:12:30Z'
    checked: {ac: [1, 2, 3, 4, 5]}
  - at: '2026-12-26T03:19:22Z'
    from: To Do
    status: Done
    checked: {ac: [6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Auftrag des Menschen via Workroot (2026-12-26): Orchestrator darf backlog, scripts/backlog.sh und git log nutzen; Schreibhoheit erweitert sich auf backlog/**. Betroffene Muster in opencode.jsonc (backlog *, *backlog.sh*, git log*), Wrapper scripts/backlog.sh, Rollen-Hook 060-role-write-scope (Role: orchestrator darf backlog/), AGENTS.md und Docs nachziehen. Rueckmeldung an opencode-slim-test ueber den Agent-Bus.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 opencode.jsonc erlaubt dem Orchestrator backlog, scripts/backlog.sh und git log (bash/shell: * bleibt deny)
- [x] #2 scripts/backlog.sh existiert mit Pflicht-Header und fuehrt die Backlog-CLI in der Git-Wurzel aus
- [x] #3 Rollen-Hook 060-role-write-scope erlaubt Role: orchestrator backlog/; Tests in tests/unit/role_write_scope.bats angepasst und gruen
- [x] #4 AGENTS.md und betroffene Docs beschreiben die neuen Orchestrator-Rechte konsistent
- [x] #5 Alle lokalen Checks gruen
- [x] #6 Rueckmeldung an opencode-slim-test per Agent-Bus gesendet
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

author: judge
created: 2026-12-26T03:12:30Z

---

Votum: PASS (Judge)

Pruefung von TASK-95 im Worktree M13/task-95-orchestrator-backlog, HEAD 53a6a02 (Basis 95f8a82, 11 Commits). Arbeitsbaum vor dem Votum sauber.

AC #1 — PASS: opencode.jsonc:116-129 (bash und shell) setzen "*": "deny" plus "backlog *", "*backlog.sh*", "git log*", "*codemap.mjs*" auf allow. Plugin-Config .opencode/oh-my-opencode-slim.json:917-929 deckungsgleich (verankerte Muster, kein fuehrendes *); Must-Fix aus dem Paladin-Votum damit geschlossen.

AC #2 — PASS: scripts/backlog.sh:1-39 mit Shebang, Pflicht-Header (# Linting Z.2, # Testing Z.3, # Frameworks Z.4), set -euo pipefail (Z.18), fuehrt die CLI in der Git-Wurzel aus (git rev-parse --show-toplevel + cd, Z.20-21) und reicht Argumente/Exit-Status durch (exec, Z.24/31/35). Tests: tests/unit/orchestrator_permissions.bats:204-249.

AC #3 — PASS: Hook .githooks/hooks/commit-msg/060-role-write-scope:86 ergaenzt role_paths um backlog/. Tests tests/unit/role_write_scope.bats:143-168 (backlog/tasks und backlog/config.yml erlaubt; Gegenprobe backlog.md abgelehnt). bats 166 ok / 0 not ok (Validator).

AC #4 — PASS: AGENTS.md (Abschnitt 0, Rollen-Tabelle, Host-Berechtigungen, Status-Uebergabe) sowie docs/workflow.md:123+130-133, docs/task-management.md:100-105, docs/plan.md:68, docs/project-start.md:81-84 beschreiben die neuen Orchestrator-Rechte konsistent.

AC #5 — PASS: Validator-Voten (3 Laeufe, letzter HEAD 799e2d3) gruen: 52 Workspace-Tests, 166 bats, fmt/clippy/cargo test/shellcheck/yamllint/markdownlint/check-relative-links/doctor.sh saemtlich Exit 0.

AC #6 — OFFEN (nicht abgehakt): Noch keine Rueckmeldung von Verteilter-Taschenrechner-rust an opencode-slim-test im Agent-Bus seit der Direktive 2026-12-26 (geprueft .bus/inbox/opencode-slim-test/ und .bus/delivered/opencode-slim-test/). Kein Code-Mangel, sondern Abschluss-Schritt nach dem Merge (wie bei den Schwesterprojekten); vor Task-Done senden und belegen.

Voten im Task vorhanden: Validator PASS (3x), Paladin PASS (Devil/Review). Keine offenen Must-Fixes. Keine neuen TODO/FIXME in den geaenderten Dateien.

Fazit: Judge-Gate PASS; AC #6 bleibt als Schritt nach dem Merge offen.

---

author: chronicler
created: 2026-12-26T03:16:26Z

---

Doku-Votum: PASS. Die beiden Findings sind geschlossen; die vorhandenen Doku-Aenderungen sind konsistent. Keine Nachbesserung noetig.

- Technische Aussagen geprueft anhand der aktualisierten AGENTS.md, opencode.jsonc, Plugin-Konfiguration und Doku.
- Markdown-Struktur/Formatierung manuell geprueft; Linkcheck nicht ausfuehrbar (keine Shell/CLI).
- Die Beschreibungen nennen jetzt *codemap.mjs*; die Doku erfasst die Befehlsmuster, die umgehbare Host-Schranke, den Index-Check durch fast-generic und das Votum-Transkriptionsverbot.

---

author: validator
created: 2026-12-26T03:18:52Z

---

Test-Gate PASS (Validator, final, HEAD d6bda69). Worktree M13/task-95-orchestrator-backlog, HEAD d6bda69, Arbeitsbaum vor Lauf sauber. Befehle und Exit-Status: scripts/cargo.sh fmt --all -- --check -> 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings -> 0; scripts/cargo.sh test --workspace -> initial Exit 101 (Infrastruktur: could not find Cargo.toml in /workdir), einmal wiederholt -> 0 (52 bestanden, 0 failed); scripts/cargo.sh test --manifest-path tests/Cargo.toml -> initial Exit 101 (Infrastruktur: manifest path tests/Cargo.toml does not exist), einmal wiederholt -> 0 (alle Suites ok, 0 failed, 1 ignoriert); shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> 0; yamllint . -> 0; bats tests/unit -> 0 (166 ok, 0 not ok); markdownlint AGENTS.md README.md CHANGELOG.md docs -> 0; python3 scripts/check-relative-links.py -> 0 (382 Links geprueft, 0 gebrochen); scripts/doctor.sh -> 0 (Projektbasis gesund); scripts/backlog.sh task list --plain -> 0 (53 Zeilen). Rollen-Schreibhoheit geprueft fuer alle 15 Commits seit Basis 95f8a82: alle Dateien innerhalb der Schreiboheit des Role-Trailers (prover nur tests/, warden .githooks/opencode.jsonc/scripts/.opencode, governance docs/CHANGELOG, orchestrator nur AGENTS.md, backlog nur backlog/**), keine Verstoesse. Logs: /tmp/opencode/task95f-*.log.

---

author: orchestrator
created: 2026-12-26T03:19:22Z

---

AC #6 erfuellt: Rueckmeldung 'erledigt' an opencode-slim-test per Agent-Bus gesendet (msg-20261226T031908.311Z-b6d7).

---
<!-- COMMENTS:END -->
