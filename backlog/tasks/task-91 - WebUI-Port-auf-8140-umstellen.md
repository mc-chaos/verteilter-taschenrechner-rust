---
id: TASK-91
title: WebUI-Port auf 8140 umstellen
status: Done
assignee: []
created_date: '2026-12-21T20:28:00Z'
updated_date: '2026-12-26T02:35:54Z'
field_updated_at:
  content: '2026-12-26T02:35:54.845Z'
  status: '2026-12-26T02:35:54.845Z'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
  - README.md
type: chore
ordinal: 212000
workflow_history:
  - at: '2026-12-26T02:35:42Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8]}
  - at: '2026-12-26T02:35:54Z'
    from: To Do
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der WebUI-Port wird von 8443/8444 auf 8140 umgestellt. Der Port-Block 8140-8149 wird bestaetigt; config/, podman-compose.yml, nginx, Playwright-baseURL sowie README/docs werden nachgezogen. Der TLS-Endpunkt bleibt Pflicht (HTTPS). Bezug: docs/SPECS.md Abschnitt 6 und Abschnitt 8.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Port-Block 8140-8149 ist bestaetigt und dokumentiert
- [x] #2 config/ ist auf Port 8140 umgestellt
- [x] #3 podman-compose.yml ist auf Port 8140 umgestellt
- [x] #4 nginx-Konfiguration ist auf Port 8140 umgestellt
- [x] #5 Playwright-baseURL ist auf Port 8140 umgestellt
- [x] #6 README und docs sind von 8443/8444 auf 8140 nachgezogen
- [x] #7 TLS-Endpunkt bleibt Pflicht (HTTPS)
- [x] #8 Alle lokalen Checks sind gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-26T02:32:28Z

---

PASS (Test-Gate, validator)

Test-Gate auf f769e67 (Branch M13/task-91-port-8140, Worktree task-91-port-8140):
- scripts/cargo.sh fmt --all -- --check: Exit 0
- scripts/cargo.sh clippy --workspace --all-targets -- -D warnings: Exit 0
- scripts/cargo.sh test --workspace: Exit 0, 52 passed, 0 failed
- scripts/cargo.sh test --manifest-path tests/Cargo.toml: Exit 0, 196 passed, 0 failed, 1 ignored (vorbestehend, kein Fehler)
- shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/*: Exit 0
- yamllint .: Exit 0
- bats tests/unit: Exit 0, 153/153 ok
- markdownlint README.md docs CHANGELOG.md: Exit 0
- python3 scripts/check-relative-links.py: Exit 0, 380 Links geprueft, 0 gebrochen
- scripts/doctor.sh: Exit 0, Projektbasis gesund

Nachvalidierung auf finalem HEAD 2ebd591 (Paladin-Fixes 2924151, 40cbb07, 2ebd591):
- markdownlint CHANGELOG.md services/webui/codemap.md: Exit 0
- python3 scripts/check-relative-links.py: Exit 0, 380/0
- scripts/cargo.sh test --manifest-path tests/Cargo.toml --test frontend_auth: Exit 0, 29 passed
- bats tests/unit/webui_nginx.bats tests/unit/compose_stack.bats tests/unit/run_e2e.bats tests/unit/stack_up.bats tests/unit/rauthy_bootstrap.bats: Exit 0, 68/68 ok

Hinweis: 1 Test in tests/Cargo.toml ist vorbestehend ignored. Keine Dateien geaendert (ausser diesem Kommentar), kein Commit durch Validator.

---

author: paladin
created: 2026-12-26T02:32:51Z

---

Finales Votum TASK-91: PASS. Alle drei Punkte sind erledigt und korrekt umgesetzt: (1) Must-Fix erledigt — services/webui/codemap.md:9 „Standard 8140, HTTPS", :24 „TLS-Port 8140 oeffentlich"; (2) Should-Fix erledigt — tests/tests/frontend_auth.rs:366,370 auf https://localhost:8140/... umgestellt, Kommentar :361-362 angepasst (TASK-91: WebUI-Port 8140); (3) Should-Fix erledigt — CHANGELOG.md:256 Fallback 8140, entspricht scripts/run-e2e.sh:205, historische 8443-Eintraege (:35, :221-222, :263) unveraendert. Verbleibende 8443-Stellen begruendet (Rauthy-intern, deterministisches JWT-Fixture backend_auth.rs:43, ADR/PDR-Vergangenheitsform, backlog/tasks, generisches Skill-Beispiel). Sicherheit bestaetigt: TLS Pflicht (nginx.conf:98), Loopback-Bind ohne 0.0.0.0 (podman-compose.yml:73, issuer-proxy.conf:23-24), keine Secrets, kein stiller Fallback (stack-up.sh:182-194). Keine offenen Punkte.

---

author: judge
created: 2026-12-26T02:35:42Z

---

PASS (Judge-Gate, judge): Alle 8 ACs belegt. #1 Port-Block 8140-8149 dokumentiert (docs/SPECS.md:417-418, docs/architecture.md:118). #2 config/env-template:8-17 Standard 8140. #3 podman-compose.yml:73 ${WEBUI_PORT:-8140}:8140. #4 nginx.conf:98 listen 8140 ssl. #5 playwright.config.ts:9, tls.spec.ts:25, auth-support.ts:188 baseURL https://localhost:8140. #6 README/docs auf 8140 nachgezogen; verbleibende 8443 begruendet (Rauthy-intern, historisch, JWT-Fixture backend_auth.rs:43). #7 TLS Pflicht (nginx.conf:98,66,102-103; https durchgehend). #8 lokale Checks gruen (Validator-PASS, Exit 0). Keine offenen Punkte.

---

author: chronicler
created: 2026-12-26T02:35:45Z

---

PASS (Doku-Gate, chronicler) — Port 8140 im Block 8140–8149, Redirects, Issuer und E2E-baseURL mit Code/Config abgeglichen; verbleibende 8443-Stellen sind als Rauthy-intern, historisch oder Test-Fixture begründet. CHANGELOG-Unreleased-Eintrag ist vorhanden und korrekt. Keine Änderungen nötig.

---

author: fast-generic
created: 2026-12-26T02:35:54Z

---

Merged: WebUI-Port auf 8140 umgestellt (TASK-91). Gates gruen.

---
<!-- COMMENTS:END -->
