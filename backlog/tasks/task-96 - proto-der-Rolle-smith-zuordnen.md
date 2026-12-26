---
id: TASK-96
title: proto/ der Rolle smith zuordnen
status: Done
assignee: []
created_date: '2026-12-26T03:26:27Z'
updated_date: '2026-12-26T03:37:24Z'
field_updated_at:
  content: '2026-12-26T03:36:53.728Z'
  status: '2026-12-26T03:37:24.078Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 217000
workflow_history:
  - at: '2026-12-26T03:26:27Z'
    status: To Do
  - at: '2026-12-26T03:36:53Z'
    checked: {ac: [1, 2, 3, 4, 5]}
  - at: '2026-12-26T03:37:24Z'
    from: To Do
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der gRPC-Protobuf-Vertrag liegt laut docs/SPECS.md Abschnitt 4 und docs/adr-0003-grpc-backend.md unter proto/calculator.proto. Die Rolle smith darf proto/ bisher nicht schreiben (Hook .githooks/hooks/commit-msg/060-role-write-scope, .opencode/oh-my-opencode-slim.json, AGENTS.md, docs/workflow.md); TASK-87 ist dadurch blockiert. Diese Aufgabe erweitert die Schreibhoheit der Rolle smith um proto/ und gleicht Hook, Host-Permissions, Regeln, Doku und Tests an.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Rollen-Hook 060-role-write-scope erlaubt der Rolle smith Pfade unter proto/ (nur mit Slash); andere Rollen unveraendert
- [x] #2 Host-Permissions (.opencode/oh-my-opencode-slim.json) erlauben smith edit und write unter proto/** und worktrees/**/proto/**; uebrige Pfade unveraendert
- [x] #3 AGENTS.md und docs/workflow.md Abschnitt 7 fuehren proto/ bei der Rolle smith
- [x] #4 Tests (bats) decken die neuen Rechte und Gegenproben ab
- [x] #5 Alle verbindlichen lokalen Pruefungen sind gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-26T03:34:27Z

---

Test-Gate PASS (Validator, HEAD 381adf7). Worktree M13/task-96-proto-smith-scope, HEAD 381adf7, Arbeitsbaum vor Lauf sauber. Befehle und Exit-Status: scripts/cargo.sh fmt --all -- --check -> 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings -> 0; scripts/cargo.sh test --workspace -> initial Exit 101 (Infrastruktur: could not find Cargo.toml in /workdir), einmal wiederholt -> 0 (52 bestanden, 0 failed); scripts/cargo.sh test --manifest-path tests/Cargo.toml -> 0 (alle Suites ok, 0 failed, 1 ignoriert); shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> 0; yamllint . -> 0; bats tests/unit -> 0 (177 ok, 0 not ok; TASK-96-Checks ok 128-138); markdownlint AGENTS.md README.md CHANGELOG.md docs -> 0; python3 scripts/check-relative-links.py -> 0 (382 Links geprueft, 0 gebrochen); scripts/doctor.sh -> 0 (Projektbasis gesund). Rollen-Schreibhoheit geprueft fuer alle 5 Commits seit Basis 6c676fe: backlog nur backlog/tasks/, prover nur tests/unit/, warden .githooks/ + .opencode/, orchestrator nur AGENTS.md, governance CHANGELOG.md + docs/, keine Verstoesse. Logs: /tmp/opencode/task96-*.log.

---

author: paladin
created: 2026-12-26T03:34:58Z

---

Votum: PASS

Must-Fix: keine. Should-Fix: keine (ein rein kosmetischer Hinweis unten).

1. Hook `.githooks/hooks/commit-msg/060-role-write-scope`
- `proto/` korrekt mit Slash und nur für `smith` ergänzt (Zeile 93: `role_paths=(src/ crates/ proto/ services/backend/ services/frontend/ services/webui/)`).
- Präfix-Logik (Zeilen 150–155): Einträge mit `/` treffen über `case "$file" in "$prefix"*` nur das Verzeichnis `proto/`. `proto.md` und `protobuf/…` werden nicht getroffen — Gegenproben in `smith_proto_scope.bats` Zeilen 158–179 bestätigen das.
- Andere Rollen unverändert (orchestrator 86, governance 90, prover 96, warden 99, backlog 102).
- Merge-Ausnahme unverändert und korrekt dokumentiert (Zeilen 111–116, Kopfkommentar 23–28). Kopfkommentar (6–31) beschreibt Mechanismus, Rollen-Quelle und Ausnahmen korrekt.
- Kein Pfad-Trick möglich: gestagte Pfade kommen aus `git diff --cached --name-only -z` (Zeile 57), sind normalisiert/repo-relativ; Präfixvergleich ist literal.

2. Plugin-Config `.opencode/oh-my-opencode-slim.json`
- smith `edit`/`write` ergänzt um `"proto/**": "allow"` und `"worktrees/**/proto/**": "allow"` (Zeilen 951/967 bzw. 986/1002); `"*": "deny"` bleibt (948/983). Kein `proto` ohne Slash, kein `**/proto/**`.
- Andere Rollen unberührt: grep nach `proto` in der Basis-Config liefert null, und `plugin_proto_locked` (bats 94–118, 233–240) deckt orchestrator/prover/warden/judge/chronicler/documenter/fast-generic ab — bei `warden` zusätzlich via `block.get("*") != "deny"`- und `"**"`-Prüfung.
- `worktrees/**/proto/**` ist konsistent mit den bestehenden `worktrees/**/src/**`-Freigaben; die Plugin-Config ist ohnehin die dokumentiert umgehbare erste Schranke (AGENTS.md „Host-Schranke … umgehbar“), die dichte Durchsetzung bleibt Hook + Test-Gate.
- JSON syntaktisch gültig (1331 Zeilen, Struktur in sich schlüssig; `json.load` im Test validiert zusätzlich).

3. Tests `tests/unit/smith_proto_scope.bats`
- Positivfälle (120–136) liefern RED vor der Änderung (Hook ohne `proto/`, Config ohne `proto/**`). Negativ-/Regressionsfälle (138–179, 181–240) sind Gegenproben. Nicht vakuum: Assertions prüfen Exit-Status, konkrete Pfadnamen und `allow`/`deny`-Werte über `json` statt Textmuster.
- Kein wichtiger Fall fehlt. (Optional: keine Hook-Gegenprobe für `prover`/`governance`, aber orchestrator+warden plus die Config-Schleife über sieben Rollen decken die Klasse ab.)

4. Konsistenz Doku
- `AGENTS.md` Rollentabelle (smith: `src/`, `crates/`, `proto/`, …), `docs/workflow.md` Zeile 125, `docs/plan.md` Zeile 70, `CHANGELOG.md` Zeile 207–208 (Changed) führen `proto/` übereinstimmend für `smith`. Fachlich belegt durch `docs/SPECS.md` §4 (Zeile 240: `proto/calculator.proto`) und `docs/adr-0003-grpc-backend.md` (Zeile 35). Smith = Produktcode/Vertrag, passt.

Kosmetischer Hinweis (kein Fix nötig)
`docs/plan.md` Zeile 70 ist als „Kurzform“ deklariert und lässt `src/` aus — vorbestehend, keine TASK-96-Regression, keine Sicherheitsrelevanz.

Kein Sicherheitsrisiko erkennbar: Die Freigabe ist exakt auf das Verzeichnis `proto/` (nicht `proto.md`/`protobuf/`) begrenzt, andere Rollen bleiben gesperrt, und der Hook setzt die Grenze dicht durch.

---

author: chronicler
created: 2026-12-26T03:35:50Z

---

Doku-Votum: PASS — Die Schreibhoheit fuer `proto/` ist in den Rollentabellen konsistent dokumentiert. TASK-96 ist im Changelog angemessen erfasst; keine Doku-Aenderungen noetig.

- Technische Angaben mit Quellen abgeglichen: AGENTS.md, docs/workflow.md, docs/plan.md, Hook und Plugin-Konfiguration stimmen ueberein.
- Markdown-Struktur und Formatierung manuell geprueft.
- Interne Links und Referenzen teilweise geprueft (relevante Links/Anker manuell); weitere Doku mit eigener Rollen-/Verzeichnisliste, die proto/ braucht, nicht gefunden.
- Changelog-Eintrag vorhanden; keine Widersprueche zu Hook oder Plugin-Konfiguration.
- Kein Shell-/Backlog-CLI verfuegbar; daher kein Kommentar direkt hinterlegt.

---

author: judge
created: 2026-12-26T03:36:53Z

---

Votum: pass

Judge-Gate (Skill judge) fuer TASK-96, Worktree M13/task-96-proto-smith-scope, HEAD 1778a3b.

Pruefung je Abnahmekriterium:
- AC #1 (Hook): PASS — .githooks/hooks/commit-msg/060-role-write-scope:93 role_paths=(src/ crates/ proto/ services/backend/ services/frontend/ services/webui/) fuehrt proto/ mit Slash nur bei smith; andere Rollen unveraendert (Zeilen 86, 90, 96, 99, 102). Praefix-Logik (Zeilen 150-155) trifft via case "$file" in "$prefix"* nur das Verzeichnis proto/, nicht proto.md oder protobuf/.
- AC #2 (Host-Permissions): PASS — .opencode/oh-my-opencode-slim.json edit: proto/** (951), worktrees/**/proto/** (967); write: proto/** (986), worktrees/**/proto/** (1002); '*' bleibt deny (948 edit / 983 write, Block-Level 940). Kein proto ohne Slash. Uebrige Pfade unveraendert.
- AC #3 (Regeln/Doku): PASS — AGENTS.md:149 (smith: src/, crates/, proto/, ...) und docs/workflow.md:125 fuehren proto/ bei smith. docs/plan.md:70 und CHANGELOG.md ebenfalls konsistent (Paladin-Zeile 74).
- AC #4 (Tests): PASS — tests/unit/smith_proto_scope.bats deckt positive proto/-Faelle (120-136), Gegenproben andere Rollen (138-156), Praefix-Grenzen proto.md/protobuf/ (158-179) und Plugin-Config-Erlaubnis/Gegenproben (181-240) ab.
- AC #5 (Pflichtchecks gruen): PASS — Validator-Votum im Task (HEAD 381adf7): 177/177 bats ok, 52 Workspace-Tests, fmt/clippy/shellcheck/yamllint/markdownlint/doctor gruen; Rollen-Schreibhoheit fuer alle 5 Commits seit Basis 6c676fe ohne Verstoesse.

Offene Auflagen aus frueheren Gates: keine (Paladin PASS ohne Must-Fix, Chronicler PASS). Keine neuen TODO-Kommentare ohne Task erkennbar. Arbeitsbaum sauber (git status --porcelain leer).

Keine blockierenden Befunde.

---
<!-- COMMENTS:END -->
