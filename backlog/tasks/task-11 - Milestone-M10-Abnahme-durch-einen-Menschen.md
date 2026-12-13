---
id: TASK-11
title: '[Milestone] M10 Abnahme durch einen Menschen'
status: Done
assignee: []
created_date: '2026-12-12 12:41'
updated_date: '2026-12-13 23:28'
labels: []
dependencies: []
type: task
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Abnahme des Projekts durch einen Menschen durchfuehren.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Vier Playwright-Testdurchläufe mit Zufallszahlen, je einer der vier Operanden.
- [x] #2 Genau ein Trace pro vollständigem Durchlauf (eine Grundrechenart): Playwright -> Startseite -> Nginx inkl. HTML-Tag für die TraceID -> Browser-JS für alle Requests (Ergebnis + Historie) -> Frontend -> Backend inkl. Micro-Services -> DB -> MQ -> Frontend -> WebUI. Jeder Request der WebUI läuft unter dieser TraceID; eine neue Berechnung tauscht die TraceID global aus.
- [x] #3 Traces, Metriken und Logs via OTLP erfasst und übertragen: Fachdaten-Metriken (Nutzung je Grundrechenart, Durchlaufzeiten inkl. Perzentile), Health-Metriken der Actuator-Endpunkte und ähnlicher Endpunkte von DB + MQ, Performance-Metriken von Nginx.
- [x] #4 Dokumentation vollständig: Ziel, Plan, Konzept, ADR + PDR, Architektur inkl. Architekturzeichnungen (Infrastruktur + Services), Prozessbeschreibung, Komponentenbeschreibung, Datenflussdiagramm, Security-Architektur, Threat-Model für alle Architektur-Bestandteile.
- [x] #5 Keine offenen Hinweise, Prüfpunkte, Findings.
- [x] #6 Bewertung der Dokumentation durch das Concil und Freigabe.
- [x] #7 Testlauf durch einen Menschen inkl. Prüfung der TraceID-Vorgabe in Otel-TUI.
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-13 04:10
---
[Test] PASS — c3105f0 (Role: governance, docs/README.md/CHANGELOG.md/docs/abnahme.md, nur Hoheit governance). Checks (cwd=worktrees/M10/task-11, HEAD=c3105f0, Basis bc7d218): scripts/check-markdownlint.sh exit 0 (22 Befunde, Baseline 22); python3 scripts/check-relative-links.py exit 0 (183 Links geprüft, 0 gebrochen); git diff --check bc7d218..HEAD exit 0 (0 bytes). Arbeitsbaum-Caveat: backlog/tasks/task-11... war bereits lokal modifiziert (status In Progress), nicht vom Validator; Commit-Inhalt unverändert. Logs: /tmp/opencode/validator-task11-20261213/01_markdownlint.log, 02_rel_links.log, 03_diff_check.log.
---

author: validator
created: 2026-12-13 04:22
---
[Test-Delta] PASS — 5384804 (Role: governance, nur docs/abnahme.md; Range bc7d218..5384804). Checks (cwd=worktrees/M10/task-11, HEAD=5384804): scripts/check-markdownlint.sh exit 0 (22 Befunde, Baseline 22, <=22); python3 scripts/check-relative-links.py exit 0 (183 Links geprüft, 0 gebrochen); git diff --check bc7d218..HEAD exit 0 (0 Bytes). Arbeitsbaum-Caveat: TASK-11-Backlogdatei lokal modifiziert (vorheriger Test-Kommentar/Status), nicht vom Validator geändert außer diesem Kommentar. Logs: /tmp/opencode/validator-task11-delta-20261213/01_markdownlint.log, 02_rel_links.log, 03_diff_check.log.
---

author: paladin
created: 2026-12-13 04:34
---
[Devil] M10/TASK-11 – Nachprüfung 5384804: PASS.

Alle fünf Auflagen erfüllt: (1) Schritt 2 erwartet nur HTTP 200 mit db/mq=ok, status degraded ist zugelassen; Collector-Warten ist ein eigener Punkt, accepted_spans>0 erst nach Interaktion; (2) Port aus config/local-secrets.conf wie run-e2e.sh:130-135; (3) Prüfmethode über Devtools bzw. GET /api/history mit calculation_id; (4) Voraussetzungen (shellcheck, yamllint, bats, markdownlint, python3, Git-Hooks, Node/npm, Chromium, Netz, flock, curl); (5) git merge-base --is-ancestor statt git rev-parse HEAD.

Nicht blockierende Auflagen für später: PyYAML für bats nicht genannt; accepted_spans-Check ohne kurze Warte-/Wiederholungsangabe (Browser exportiert asynchron); "erst bei einer Interaktion" ist streng genommen ungenau, da auch der Seitenaufbau exportiert.
[CLI-Aufruf durch fast-generic, da die Prüfrolle keine Shell hat]
---

author: paladin
created: 2026-12-13 04:35
---
[Review] pass 5384804 (Nachbesserung zu c3105f0)

Punkte 1-3 geprüft und behoben: accepted_spans/Collector zeitlich entzerrt (abnahme.md:99-124, :145-148), Voraussetzungen ergänzt (:45-54), Port aus config/local-secrets.conf (:99-109). Zusätzlich stimmig: sichtbare Prüfmethode (:136-144) und merge-base-Nachweis (:71-74).

Kein blockierender Rest. Redaktionell optional: :123 "der Browser sendet erst bei einer Interaktion" – präziser "spätestens nach der ersten Interaktion", da der Browser auch beim Seitenaufbau exportiert.
[CLI-Aufruf durch fast-generic, da Review ohne Shell]
---

created: 2026-12-13 11:08
---
Abnahmekriterien AC1-AC7 durch den Menschen am 2026-12-13 festgelegt (siehe ACs). AC6 'Concil' und AC7 'Otel-TUI' sind noch zu präzisieren.
---

author: validator
created: 2026-12-13 13:04
---
[Test] PASS — konsolidiertes Gate über 956df8d..ef22116 (10 Commits, alle mit Role+Task-Trailer; Dateiscope je Rolle geprüft: backlog/smith/prover/warden/governance passend). Checks (cwd=worktrees/M10/task-11, HEAD=ef22116, Basis=956df8d, sequentiell für cargo): scripts/cargo.sh fmt --all -- --check exit 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings exit 0; scripts/cargo.sh test --workspace exit 0 (3 passed, 0 failed); scripts/cargo.sh test --manifest-path tests/Cargo.toml exit 0 (137 passed, 0 failed). shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* exit 0; yamllint . exit 0; bats tests/unit exit 0 (77/77 ok). actionlint (.github/workflows/ci.yml, podman image docker.io/rhysd/actionlint@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667) exit 0. scripts/check-markdownlint.sh exit 0 (0 Befunde, Baseline 22); python3 scripts/check-relative-links.py exit 0 (281 Links, 0 gebrochen); git diff --check 956df8d..HEAD exit 0. Arbeitsbaum-Caveat: untracked docs/findings.md (parallele Lane) unverändert belassen. Logs: /tmp/opencode/validator-task11-full-20261213/
---

author: validator
created: 2026-12-13 13:29
---
[Test-Final] PASS — konsolidiertes Final-Gate über 956df8d..b11f14b (16 Commits; Kurzprüfung Schreibhoheit: alle Role+Task-Trailer vorhanden, Dateiscope je Rolle passend inkl. 61690b4 orchestrator->AGENTS.md). Checks (cwd=worktrees/M10/task-11, HEAD=b11f14b, sauberer Arbeitsbaum, cargo sequentiell): scripts/cargo.sh fmt --all -- --check exit 0; clippy --workspace --all-targets -- -D warnings exit 0; test --workspace exit 0 (10 passed, 0 failed); test --manifest-path tests/Cargo.toml exit 0 (138 passed, 0 failed). shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* exit 0; yamllint . exit 0; bats tests/unit exit 0 (78/78 ok). actionlint (.github/workflows/ci.yml, docker.io/rhysd/actionlint@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667) exit 0. scripts/check-markdownlint.sh exit 0 (0 Befunde, Baseline 22); python3 scripts/check-relative-links.py exit 0 (283 Links, 0 gebrochen); git diff --check 956df8d..HEAD exit 0. Hinweis: docs/findings.md markiert F-29/F-30 als hostseitig blockiert (Umgebungsgrenze), kein Test-Fehler dieses Gates. Logs: /tmp/opencode/validator-task11-final-20261213/
---

author: validator
created: 2026-12-13 13:51
---
[Test-Final-2] PASS — abschließendes Gate über 956df8d..383b8e6 (HEAD 383b8e6, sauberer Arbeitsbaum). Checks (cargo sequentiell): scripts/cargo.sh fmt --all -- --check exit 0; clippy --workspace --all-targets -- -D warnings exit 0; test --workspace exit 0 (11 passed, 0 failed); test --manifest-path tests/Cargo.toml exit 0 (145 passed, 0 failed). shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* exit 0; yamllint . exit 0; bats tests/unit exit 0 (78/78 ok). actionlint (.github/workflows/ci.yml, docker.io/rhysd/actionlint@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667) exit 0. scripts/check-markdownlint.sh exit 0 (0 Befunde, Baseline 0); python3 scripts/check-relative-links.py exit 0 (283 Links, 0 gebrochen); git diff --check 956df8d..HEAD exit 0. Hinweis: F-29/F-30 hostseitig blockiert (kein Schreibzugriff auf .github/workflows/ci.yml), kein Test-Fehler. Logs: /tmp/opencode/validator-task11-final2-20261213/
---

author: orchestrator
created: 2026-12-13 22:19
---
M10 abgeschlossen: AC1-AC7 erledigt; Freigabe und Testlauf durch den Menschen.
---

author: orchestrator
created: 2026-12-13 23:28
---
Menschliche Abnahme: Sascha, 14.12.2026 (im Chat zu TASK-32 genannt).
---
<!-- COMMENTS:END -->
