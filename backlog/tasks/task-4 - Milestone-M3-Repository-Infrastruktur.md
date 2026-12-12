---
id: TASK-4
title: '[Milestone] M3 Repository Infrastruktur'
status: Done
assignee: []
created_date: '2026-12-12 12:41'
updated_date: '2026-12-12 21:54'
labels: []
dependencies: []
type: task
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Repository-Infrastruktur mit Hooks, Skripten und Qualitaetswerkzeugen aufbauen.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-12 21:54
---
M3-Arbeit abgeschlossen: warden (scripts/run-e2e.sh WEBUI_PORT aus lokaler Konfiguration, scripts/stack-up.sh Compose-Validierung vor up, Pre-Push-Meldung ohne PR-Bezug), smith (Containerfiles backend/frontend: Multi-Stage, non-root 10001, curl, HEALTHCHECK) und Dokumentation. Task hat keine Abnahmekriterien.
---

author: validator
created: 2026-12-12 21:54
---
Test-Gate PASS auf 86419cf (Auflage-Fix danach separat geprueft): shellcheck Exit 0, yamllint Exit 0, bats 46/46, scripts/doctor.sh Exit 0, podman-compose config -q Exit 0, git diff --check Exit 0, cargo fmt/clippy Exit 0, cargo test --workspace Exit 0, cargo test tests/Cargo.toml 101 passed. Nach dem Auflage-Fix 82ff7ef: bash -n, shellcheck und bats 46/46 erneut Exit 0. [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 21:54
---
Review-Gate pass auf 82ff7ef: Auflage (E2E_BASE_URL nutzt webui_port) erfuellt; Containerfiles gepinnt/Multi-Stage/non-root, Skripte fehlerfest, Pre-Push-Verhalten unveraendert. Optional: Digest-Pinning, podman-compose-Version pinnen. [CLI-Aufruf durch fast-generic]
---

author: chronicler
created: 2026-12-12 21:54
---
Doku: CHANGELOG, README, docs/testing.md, docs/architecture.md, docs/security.md auf den Ist-Zustand gebracht (Commit 8a8c5f0). Offen/ausserhalb: README-Setup nennt Remote/PR statt lokalem Merge; .dockerignore/.containerignore env-Ausschluss vom Host-Sentinel blockiert; .github/workflows fehlt (M9). [CLI-Aufruf durch fast-generic]
---
<!-- COMMENTS:END -->
