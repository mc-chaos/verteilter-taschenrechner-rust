---
id: TASK-89
title: Auth-Pflicht absichern
status: Done
assignee: []
created_date: '2026-12-21T20:28:00Z'
updated_date: '2026-12-26T08:13:46Z'
field_updated_at:
  status: '2026-12-26T08:08:41.043Z'
  content: '2026-12-26T08:13:46.650Z'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 210000
workflow_history:
  - at: '2026-12-26T07:54:51Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9]}
  - at: '2026-12-26T08:08:41Z'
    from: To Do
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Anonymer Zugriff auf Taschenrechner, History und OTLP-Gateway wird unterbunden (401). Robot-Framework-Tests sichern Login, Zugriffsschutz, Logout, erneuten Login als anderer User und getrennte History je User ab. Bezug: docs/SPECS.md Abschnitt 15.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Anonymer Zugriff auf den Taschenrechner liefert 401
- [x] #2 Anonymer Zugriff auf die History liefert 401
- [x] #3 Anonymer Zugriff auf das OTLP-Gateway liefert 401
- [x] #4 Robot-Framework-Test a) Login ist erfolgreich
- [x] #5 Robot-Framework-Test b) kein Zugriff ohne Anmeldung
- [x] #6 Robot-Framework-Test c) Logout funktioniert
- [x] #7 Robot-Framework-Test d) Login als anderer User nach Logout funktioniert
- [x] #8 Robot-Framework-Test e) getrennte History je User ohne Vermischung
- [x] #9 Robot-Framework-Tests laufen gruen in CI
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-26T07:18:50Z

---

Test-Gate PASS (validator, Branch M13/task-89-auth-robot-tests, ce00a57..e510a20).

1. Commit-/Rollenpruefung: 10 Commits, alle mit Role:/Task: TASK-89. Rollen eingehalten: Warden (scripts/run-robot.sh, scripts/stack-up.sh, scripts/stack-down.sh, .github/workflows/ci.yml), Prover (tests/robot/auth.robot, tests/robot/resources/auth.resource, tests/robot/requirements.txt), Smith (services/backend/Containerfile), Orchestrator (codemap.md, scripts/codemap.md, services/backend/codemap.md). Keine Manifeste geaendert, keine fremden Dateien, keine Secret-Muster in Diffs/HEAD.

2. Pflichtpruefungen (Worktree, Logs /tmp/opencode/validator-task89-*.log):
- scripts/cargo.sh fmt --all -- --check: Exit 0
- scripts/cargo.sh clippy --workspace --all-targets -- -D warnings: Exit 0
- scripts/cargo.sh test --workspace: Exit 0 (alle Suites ok, 0 failed)
- scripts/cargo.sh test --manifest-path tests/Cargo.toml: Exit 0 (alle Suites ok, 0 failed)
- shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/*: Exit 0
- yamllint .: Exit 0
- bats tests/unit: initial Exit 1 (Test 52 roles.sql, tests/unit/db_migrations.bats:300, transient podman/psql-Fehler 'could not open file global/pg_filenode.map: Permission denied'); Einzeltest und vollstaendiger Wiederholungslauf 177/177 ok, Exit 0. Kein Bezug zur TASK-89-Diffstrecke (tests/unit unveraendert), als umgebungsbedingt/flaky gewertet.
- scripts/doctor.sh: Exit 0 (Projektbasis gesund)
- scripts/check-markdownlint.sh: Exit 0 (0 Befunde, Baseline 0; markdownlint im PATH)
- python3 scripts/check-relative-links.py: Exit 0 (382 Links, 0 gebrochen)

3. Robot-/Runner-Nachweis: /tmp/opencode/run-robot-e2e-fresh.log: 5 tests, 5 passed, 0 failed; Bootstrap (Rollen/Nutzer/OIDC-Clients) lief; Stack-Teardown inkl. Volumes lief. tmp/fresh-status.txt: run_robot_exit=0, admin_sub_after_remove=0 (frische DB ohne ADMIN_SUB), restore_ok=yes. reports/robot/output.xml: 5/5 Tests PASS. git diff 7a7bdbb..HEAD --stat: nur codemap.md, scripts/codemap.md, services/backend/codemap.md -> Wiederverwendung des Laufs auf 7a7bdbb zulaessig.
Statisch: bash -n scripts/run-robot.sh scripts/stack-up.sh scripts/stack-down.sh Exit 0; scripts/run-robot.sh --help Exit 0; scripts/stack-up.sh --help Exit 0 (zeigt --bootstrap); yamllint .github/workflows/ci.yml Exit 0. actionlint/zizmor lokal nicht installiert. Workflow-Konventionen geprueft: alle uses per SHA gepinnt, persist-credentials: false an allen 5 Checkouts, apt-Ausnahme dokumentiert.

4. AC-Bezug: #1-#3 durch tests/tests/frontend_auth.rs (protected_routes_without_session_return_401_with_challenge, inkl. /api/calculate, /api/history, /otel/v1/{traces,metrics,logs}) und tests/robot/auth.robot (Test 2) belegt; #4-#8 durch tests/robot/auth.robot (5/5 im End-to-End-Lauf); #9 durch CI-Job robot-auth + scripts/run-robot.sh (Lauf Exit 0, frische DB ohne ADMIN_SUB). CI-Lauf selbst lokal nicht simulierbar; Job/Workflow sind schluessig (Rootless Podman + python3-venv via apt, projektlokales podman-compose==1.6.0, Aufruf bash scripts/run-robot.sh, Wegwerf-Secrets auf dem Runner). Restrisiko: tatsaechliche Ausfuehrung auf ubuntu-24.04-Runner (Rootless Podman/Compose) bleibt remote zu bestaetigen.

Votum: PASS.

---

author: validator
created: 2026-12-26T07:37:19Z

---

Delta-Revalidierung Test-Gate PASS (validator, Branch M13/task-89-auth-robot-tests, e510a20..f63117c).

1. Rollen-/Umfangspruefung e510a20..HEAD (3 Commits, alle mit Role:/Task: TASK-89):
- 1720ccc prover: tests/robot/resources/auth.resource (Passwoerter als Secret-Variablen, Fill Secret, Admin-Zugang entfernt) -> innerhalb prover/tests/robot.
- 13814c9 warden: scripts/run-robot.sh (ensurepip-Check, Admin-Credentials entfernt), .github/workflows/ci.yml (timeout-minutes 60) -> innerhalb warden.
- f63117c governance: CHANGELOG.md, README.md, docs/SPECS.md, docs/fine-concept-auth.md, docs/index.md, docs/quality.md, docs/robotframework-atdd.md, docs/testing.md -> innerhalb governance.
Keine Manifeste oder unerwarteten Dateien; keine Secrets im Diff (nur Variablennamen/Platzhalter/Doku).

2. Gezielte Pruefungen (Logs /tmp/opencode/validator-task89-delta-*.log):
- shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/*: Exit 0
- bash -n scripts/run-robot.sh scripts/stack-up.sh scripts/stack-down.sh: Exit 0
- yamllint .: Exit 0
- bats tests/unit: Exit 0 (177/177 ok)
- PATH="/home/sbrechmann/.npm-global/bin:$PATH" scripts/check-markdownlint.sh: Exit 0 (0 Befunde, Baseline 0)
- python3 scripts/check-relative-links.py: Exit 0 (383 Links, 0 gebrochen)
- scripts/run-robot.sh --help: Exit 0
- yamllint .github/workflows/ci.yml: Exit 0
Rust-Pruefungen nicht wiederholt: git diff e510a20..HEAD --stat enthaelt keine Rust-Quellen und keine Manifeste (nur Workflow, scripts/run-robot.sh, tests/robot/resources/auth.resource, Doku); die Rust-Gates auf e510a20 bleiben gueltig.

3. End-to-End-Nachweis: reports/robot/output.xml (Zeitstempel 2026-12-26 08:32, Commit 13814c9 08:26) 5 Tests, 5 passed, 0 failed, 0 skipped, Suite PASS; /tmp/opencode/run-robot-e2e-final.log zeigt Rauthy-Bootstrap (Start und Abschluss), '5 tests, 5 passed, 0 failed' und vollstaendigen Stack-Abbau. Exit-Status ist in der Logdatei nicht separat protokolliert, folgt aber aus 5/5 PASS und abgeschlossenem Teardown (Exit 0). git diff 13814c9..HEAD --stat zeigt nur die 8 Doku-Dateien aus f63117c -> Wiederverwendung des Laufs auf 13814c9 zulaessig.
Maskierung: grep -c 'Fill Secret' reports/robot/output.xml = 15. Boolean-Scan gegen config/local-secrets.conf (Werte nicht ausgegeben): RAUTHY_USER1_PASSWORD und RAUTHY_USER2_PASSWORD weder in reports/robot/{output.xml,log.html,report.html} noch in reports/robot/** noch in /tmp/opencode/run-robot-e2e-final.log enthalten (jeweils nein).

Votum: PASS.

---

author: paladin
created: 2026-12-26T07:38:27Z

---

## Votum: PASS (Review + Re-Review)

**AC-Bewertung (je ein Satz):**

- **#1** Anonymer `GET /api/history` liefert 401 inkl. `WWW-Authenticate: Bearer …` und nicht-leerem `detail` — belegt in `tests/robot/auth.robot` (Zugriffstest) und `tests/robot/resources/auth.resource` (`Get Without Session Should Be Unauthorized`).
- **#2** Anonymer `POST /api/calculate` liefert 401 mit Bearer-Challenge — belegt in `tests/robot/auth.robot` (`Post Without Session Should Be Unauthorized`) und zusätzlich unit-nah in `tests/tests/frontend_auth.rs` (`protected_routes_without_session_return_401_with_challenge`).
- **#3** Anonyme OTLP-Gateway-Pfade `/otel/v1/{traces,metrics,logs}` liefern 401 mit Challenge — belegt in `tests/robot/auth.robot` (drei POST-Assertions).
- **#4** Login über die Rauthy-IdP-Seite ist erfolgreich (Rechner sichtbar, Historie geladen) — belegt in `tests/robot/auth.robot` Test „Login ueber die IdP-Seite ist erfolgreich“.
- **#5** Ohne Anmeldung kein Zugriff (IdP-Redirect, Rechner nicht sichtbar) — belegt im Test „Ohne Anmeldung kein Zugriff auf Rechner und API“.
- **#6** Logout beendet die Session (Historie danach 401, Polling) — belegt im Test „Logout beendet die Session“.
- **#7** Login als anderer User nach Logout funktioniert (Berechnung 2+3=5) — belegt im Test „Login als anderer Nutzer nach Logout ist moeglich“.
- **#8** Getrennte Historie je User ohne Vermischung (Kreuz-Trennung user1/user2 in beide Richtungen) — belegt im Test „Historie ist je Nutzer getrennt“.
- **#9** Robot-Tests grün in CI — Job `robot-auth` in `.github/workflows/ci.yml` definiert (Rootless Podman, `python3-venv`, `podman-compose==1.6.0`, Exit-Code wird weitergereicht, kein stiller Skip); End-to-End-Lauf `scripts/run-robot.sh` auf `13814c9`: Exit 0, 5/5 passed/0 failed/0 skipped.

**Findings:**

- **Should-Fix 1 (Passwort-Klartext in Robot-Logs) — geschlossen.** Passwort via `Fill Secret` (`auth.resource`), `robot.utils.Secret`-Variablen und typisiertem Argument `${password: Secret}`; `Fill Text` nur noch für E-Mail/Operanden. Log-Scan über `output.xml`/`log.html`/`report.html`/`playwright-log.txt`: keine Klartext-Passwörter.
- **Should-Fix 2 (venv-Check unzureichend) — geschlossen.** `python3 -c 'import ensurepip'` mit deutscher Meldung + Exit 1; Stub-Nachweis belegt alte/neue Variante.
- **Nit 3 (Admin-Credentials Pflicht ohne Nutzung) — geschlossen.** `RAUTHY_ADMIN_*` aus Pflichtliste/Laden/Export entfernt; Suite und Runner referenzieren nur noch user1/user2.
- **Nit 6 (Doku) — geschlossen.** `robotframework-atdd.md` beschreibt den realen Bestand; `testing.md`, `quality.md`, `SPECS.md`, `fine-concept-auth.md`, `index.md`, `README.md`, `CHANGELOG.md` stimmen mit dem Code überein.
- **Nit 4 (Duplikation run-e2e/run-robot) — offen, kein Blocker** (Wartbarkeitshinweis für spätere Welle).
- **Nit 5 (Browser-Cache in CI) — offen, kein Blocker** (Timeout auf 60 min angehoben; Chromium-Download bleibt ungecacht).

**Merge-Freigabe:** ja. Kein offenes Must-Fix/Should-Fix.

**Hinweis:** Der grüne Remote-CI-Lauf auf `ubuntu-24.04` entsteht erst mit dem Push/PR; der Beleg ist aktuell der lokale End-to-End-Lauf (5/5) plus korrekt definierter Job.

---

author: chronicler
created: 2026-12-26T07:38:27Z

---

## Votum: PASS (Dokumentation)

Commit `f63117c` aktualisiert acht Dateien: `CHANGELOG.md`, `README.md`,
`docs/SPECS.md`, `docs/fine-concept-auth.md`, `docs/index.md`,
`docs/quality.md`, `docs/robotframework-atdd.md` und `docs/testing.md`.

Dokumentiert sind die Robot-Suite unter `tests/robot/`, der Runner
`scripts/run-robot.sh`, der CI-Job `robot-auth` mit 60 Minuten Timeout,
`stack-up.sh --bootstrap`, der worktree-feste `stack-down.sh` und `protoc`
im Backend-Containerfile. Playwright-E2E bleibt von CI abgegrenzt.

Prüfnachweis: Markdownlint 0 Befunde bei Baseline 0; Relative-Linkcheck
mit 383 Links und 0 gebrochenen Links; Dokumentation gegen den Code
abgeglichen. Offene Punkte: keine.

---

author: judge
created: 2026-12-26T07:55:35Z

---

## Votum: PASS (Judge, ACs #1–#9)

Geprüft gegen Artefakte/Nachweise und den CI-Stand von PR #37 (Branch M13/task-89-auth-robot-tests, HEAD f63117c).

AC-Bewertung (je belegt):
- #1 Anonymer Zugriff Taschenrechner 401: tests/tests/frontend_auth.rs:882 (POST /api/calculate 401 + WWW-Authenticate Bearer) und tests/robot/auth.robot:26-45.
- #2 Anonyme History 401: frontend_auth.rs:887 (GET /api/history) und auth.robot:36.
- #3 Anonymes OTLP-Gateway 401: frontend_auth.rs:899-901 (POST /otel/v1/{traces,metrics,logs}) und auth.robot:39-44.
- #4 Login erfolgreich: auth.robot:16-24 (Test „Login ueber die IdP-Seite ist erfolgreich“).
- #5 kein Zugriff ohne Anmeldung: auth.robot:26-45.
- #6 Logout: auth.robot:47-56 („Logout beendet die Session“).
- #7 Login als anderer User: auth.robot:58-67.
- #8 getrennte History je User: auth.robot:69-87.
- #9 Robot-Tests gruen in CI: PR #37, Job „Robot-Akzeptanztests (Auth)“ PASS in beiden Läufen (Push 13m14s, PR 10m36s; Runs 51916672514/51916685758). Zusätzlich lokaler End-to-End-Lauf 5/5 (Validator-Nachweis reports/robot/output.xml, /tmp/opencode/run-robot-e2e-final.log).

End-to-End/Runner: lokaler Lauf auf 13814c9 Exit 0, 5/5 passed/0 failed/0 skipped, Bootstrap via --bootstrap, Passwörter maskiert (Fill Secret 15x), kein Klartext in Reports/Log (Validator-Delta-Revalidierung PASS).

Gate-Reihenfolge: Test (validator PASS + Delta PASS) → Judge (dieses Votum); Review (paladin PASS) und Doku (chronicler PASS) liegen nach dem Test vor, Doku vor Merge. Vollständig und passend zu den Artefakten.

Offener Punkt (kein AC von TASK-89; Merge-Blocker separat zu klären):
- OSV-Scan CI-Job ROT (Run 51916685773, Job 160514131559): tests/robot/requirements.txt:7 (robotframework-requests==0.9.7) zieht transitive Abhängigkeit requests@2.9.2, vom OSV-Scanner als verwundbar gemeldet (CVE-2018-18074, CVE-2023-32681, CVE-2024-35195, CVE-2024-47081, CVE-2026-25645; Code-Scanning-Alerts 385–394). Behebung: requests modern pinnen (vgl. .agents/skills/rf-setup/assets/examples/requirements.txt requests>=2.34.2). Kein Abnahmekriterium von TASK-89; Merge erst nach Grün (Orchestrator-Entscheid).

Alle übrigen PR-Checks grün (18/19): Lint, Rust, bats, Secret Scan, actionlint, zizmor, DevSkim, CodeQL, Dependency Review.

Status bleibt To Do; nichts committet/gepusht.

---

author: validator
created: 2026-12-26T08:00:29Z

---

Delta-Revalidierung #2 Test-Gate PASS (validator, Branch M13/task-89-auth-robot-tests, f63117c..188b879).

1. Commit 188b879 (prover) aendert nur tests/robot/requirements.txt (requests==2.34.2) mit Trailer Role: prover/Task: TASK-89; keine Manifeste/unerwarteten Dateien, keine Secrets im Diff.
2. Frische Venv-Installation: pip install Exit 0, pip check Exit 0 (No broken requirements found); Versionen requests 2.34.2, robotframework-requests 0.9.7, robotframework 7.5.1, robotframework-browser 21.1.1. OSV-API-Abfrage requests 2.34.2 (PyPI): HTTP 200, 0 Vulns. Markdownlint/Linkcheck/shellcheck/yamllint nicht wiederholt, da 188b879 nur requirements.txt aendert und deren Eingaben unberuehrt sind.
3. End-to-End scripts/run-robot.sh: Exit 0; reports/robot/output.xml (Start 2026-12-26 08:59:17) 5 tests, 5 passed, 0 failed, 0 skipped; Bootstrap und Stack-Abbau im Log; grep -c 'Fill Secret' = 15; Boolean-Scan: RAUTHY_USER1_PASSWORD und RAUTHY_USER2_PASSWORD weder in output.xml/log.html/report.html noch im Run-Log enthalten (jeweils nein). Projekt-Venv tmp/robot-venv enthielt requests 2.34.2, Lauf nutzte den Pin.
Befund (nicht blockierend): scripts/run-robot.sh:293-297 installiert requirements.txt nur bei fehlendem robot/rfbrowser und aktualisiert einen bestehenden Venv nicht; bei kuenftigen Pin-Aenderungen auf Hosts mit bestehendem Venv kann der Runner alte Pakete verwenden (frische CI-Venvs installieren neu). Venv wurde nicht veraendert.

Votum: PASS.

---

author: judge
created: 2026-12-26T08:00:50Z

---

## Nachtrag Judge (Delta 188b879): PASS unveraendert

Der nach meinem PASS auf f63117c hinzugekommene Commit 188b879 (prover, Trailer TASK-89) aendert ausschliesslich tests/robot/requirements.txt (Pin requests==2.34.2) und adressiert damit exakt den von mir vermerkten OSV-Scan-Blocker (5 CVEs gegen transitives requests@2.9.2).

Mein PASS gilt weiterhin; ACs #1–#9 bleiben unveraendert belegt und abgehakt. Die Validator-Delta-Revalidierung #2 (f63117c..188b879) ist PASS (Venv-Install + pip check ok, OSV-API 0 Vulns, Robot-End-to-End 5/5 mit neuem Pin, Fill Secret 15x, kein Klartext-Passwort). Der finale CI-Nachweis auf 188b879 (bzw. dem Task-Done-Commit, insbesondere OSV-Scan gruen) wird vom Orchestrator nachgefuehrt.

Status bleibt To Do; nichts gestaged/committet/gepusht.

---

author: validator
created: 2026-12-26T08:13:46Z

---

Delta-Revalidierung #3 Test-Gate PASS (validator, Branch M13/task-89-auth-robot-tests, 188b879..f43c0ff).

1. Commit-Umfang: 9115bdf (Role backlog) aendert nur backlog/tasks/task-89 - Auth-Pflicht-absichern.md (Status Done, ACs und Voten erhalten); f43c0ff (Role prover) aendert nur tests/robot/requirements.txt (zusaetzlich certifi==2026.11.20 und idna==3.22). Trailer ok, keine Manifeste/unerwarteten Dateien, keine Secrets im Diff.
2. Frische Venv /tmp/opencode/validator-req-check3: pip install Exit 0, pip check Exit 0 (No broken requirements found); Versionen requests 2.34.2, certifi 2026.11.20, idna 3.22, robotframework-requests 0.9.7 (robotframework 7.5.1, robotframework-browser 21.1.1 unveraendert).
3. Lokaler OSV-Scan (/tmp/opencode/osv-scanner scan source -r . --no-ignore --include-git-root --x-exclude .agents/skills/rf-setup/assets/examples --x-exclude tmp --format table): Exit 0, 'No issues found', 0 Befunde; requirements.txt mit 6 Paketen und beide Cargo.lock mit je 289 Paketen gescannt.
4. E2E-Wiederverwendung: tmp/robot-venv enthaelt exakt requests 2.34.2, certifi 2026.11.20, idna 3.22 und robotframework-requests 0.9.7 (dist-info 07:33, also vor dem Lauf 08:59); der Lauf aus Delta #2 (/tmp/opencode/run-robot-e2e-reqfix.log: Exit 0, 5/5 PASS, 0 failed, 0 skipped, Bootstrap und Stack-Abbau) deckt diese Versionen ab. Kein erneuter Lauf noetig; f43c0ff aendert nur requirements.txt. Boolean-Scan aus Delta #2: keine Klartext-Passwoerter in Reports/Log.
Offener Hinweis (nicht blockierend): scripts/run-robot.sh:293-297 installiert requirements.txt nur bei fehlender robot/rfbrowser und aktualisiert bestehende Venvs nicht; frische CI-Venvs installieren neu, Host-Venvs brauchen bei Pin-Aenderungen manuelle Aktualisierung.

Votum: PASS.

---
<!-- COMMENTS:END -->
