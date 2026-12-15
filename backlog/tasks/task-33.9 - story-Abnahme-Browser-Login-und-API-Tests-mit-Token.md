---
id: TASK-33.9
title: '[story] Abnahme: Browser-Login und API-Tests mit Token'
status: Done
assignee: []
created_date: '2026-12-14 09:41'
updated_date: '2026-12-15 04:30'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 73000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ist-Zustand nach Implementierung: Auth aktiv, IdP im Compose, TLS per step-ca. Abnahme prueft Browser-Login ueber IdP sowie API-Tests mit gueltigem/ungueltigem Token und belegt die ACs des Milestones.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: judge
created: 2026-12-15 04:15
---
Judge-Votum (Runde 2, Endstand HEAD 0a330bd, Branch M11/task-33.9-acceptance): PASS

| Kriterium | Urteil | Beleg |
| --- | --- | --- |
| Browser-Login ueber IdP | erfuellt | tests/e2e/auth.spec.ts:25,43,84; tmp/e2e-run15.log Tests 6-8 (28 passed) |
| API mit gueltigem Token (Rollen/Eigentum) | erfuellt | tests/e2e/api-auth.spec.ts:143,165,185,212; e2e-run15 Tests 2-5 |
| API ohne/ungueltigem Token 401 | erfuellt | tests/e2e/api-auth.spec.ts:119; e2e-run15 Test 1 |
| Milestone-AC1 unauthentifiziert abgelehnt, inkl. OTLP (B1) | erfuellt | services/frontend/src/api.rs:135-138 (OTLP hinter require_session); tests/e2e/observability.spec.ts:356-368 exakt 401 + Bearer-Challenge; e2e-run15 Test 28 |
| Milestone-AC2/AC3 Rollen + per-User-Historie | erfuellt | api-auth.spec.ts:143,165,185; bats-verify3 ok 119,132,133 |
| Milestone-AC4 IdP im Compose | erfuellt | auth.spec.ts:43 Login ueber Rauthy-Seite; e2e-run15 Tests 6-8 |
| Milestone-AC5 TLS-Leaf Dev-CA (B2) | erfuellt | services/webui/entrypoint.sh:48 SAN localhost+webui; HTTPS-E2E e2e-run15 |
| Milestone-AC6 Stories belegt | erfuellt | TASK-33.2 bis 33.8 Done; TASK-33.9.1 bis .13 Done (backlog/tasks/task-33.*.md) |
| M1 run-e2e Secrets | behoben | scripts/run-e2e.sh:33 MAIN_ROOT-Secrets, :65 load_e2e_secrets, :85 require_e2e_secrets (Pflichtwerte, kein stiller Skip) |
| M3 Header auf /auth/ | behoben | services/webui/nginx.conf:101-107 nur Permissions-Policy in /auth/v1/, WebUI-CSP-Vererbung dort bewusst unterdrueckt |
| N3 keine 8443-Redirect-Defaults | behoben | services/frontend/src/auth.rs:207-208 beide URIs Pflicht (required), Test auth_config_requires_both_redirect_uris |
| Frische Pruefkette | gruen | tmp/bats-verify3.log 1..133 ok; tmp/cargo-test-ws-verify3.log / cargo-test-manifest-verify3.log alle test result ok; cargo-fmt-verify3b.log leer (Exit 0), clippy Finished; tmp/doctor-verify3.log gesund; shellcheck+yamllint vom Judge erneut Exit 0; e2e-run15 28 passed kurz vor Commit 0a330bd, Baum danach sauber (git status leer) |

Offen, nicht blockierend (Folge-Auflagen, kein AC widerlegt): M2 Playwright ignoreHTTPSErrors (tests/e2e/playwright.config.ts:25) - Browser-E2E verifiziert Kette/SAN nicht selbst; N2 State-Cookie-Bindung; N4 Token-Hygiene; N5 Admin-Pfad-Heuristik (nginx.conf:94, Kommentar nennt Verifikation gegen Rauthy 0.38.3 offen); N6 Admin-History-Reihenfolge. Fuer diese Punkte sind Folge-Tasks anzulegen; sie aendern kein Abnahmeurteil zu den oben belegten Kriterien.

Keine neuen TODO-Kommentare ohne Task im Diff (git diff main..HEAD, keine TODO-Zeilen). Doku-Gate steht nach Review noch aus (Gate-Kette), ist kein Judge-Blocker. Story abschliessbar nach gruenem Review + Doku-Gate.
---

author: orchestrator
created: 2026-12-15 04:30
---
Abnahme gruen: E2E 28/28 (0 skips), bats, cargo, shellcheck, yamllint, doctor. Judge PASS, Devil PASS (nach Nachpruefung), Review PASS. Offene Folgeauflagen in TASK-33.12/33.13.
---
<!-- COMMENTS:END -->
