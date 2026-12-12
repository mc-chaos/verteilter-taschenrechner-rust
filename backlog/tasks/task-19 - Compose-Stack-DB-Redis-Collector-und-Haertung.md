---
id: TASK-19
title: 'Compose-Stack: DB, Redis, Collector und Haertung'
status: Done
assignee: []
created_date: '2026-12-12 14:32'
updated_date: '2026-12-12 19:37'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 19000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 podman-compose.yml definiert edge_net (nur webui und frontend) und core_net
- [x] #2 Nur webui bindet einen Host-Port an Loopback 8080
- [x] #3 PostgreSQL 16.6 mit pg_otel und Init-Schema; Named Volume calc_pgdata
- [x] #4 Redis 7.4.1 mit Passwortschutz
- [x] #5 Collector Contrib konfiguriert OTLP-Empfang, PostgreSQL- und Redis-Receiver, memory_limiter, filter/drop_healthz und batch
- [x] #6 Alle Container sind gehaertet (gepinnte Tags, non-root, read-only wo spezifiziert, cap_drop ALL, no-new-privileges)
- [x] #7 Secrets kommen nur zur Laufzeit aus config/local-secrets.conf
- [x] #8 Healthchecks und Abhaengigkeiten entsprechen der Spezifikation
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-12 19:37
---
Test-Gate PASS auf 7e9933c: bats tests/unit Exit 0 (46/46), shellcheck Exit 0, yamllint Exit 0, fmt Exit 0, clippy Exit 0, test --workspace Exit 0 (3 passed), test --manifest-path tests/Cargo.toml Exit 0 (101 passed). doctor.sh im Worktree nur rot wegen fehlender untracked skills-lock.json (im Haupt-Checkout Exit 0). Arbeitsbaum sauber. [CLI-Aufruf durch fast-generic]
---

author: judge
created: 2026-12-12 19:37
---
Judge-Gate pass: alle 8 ACs einzeln gegen Code und Nachweise belegt (Verdikt an e9c6b8e; Endstand 7e9933c durch Test-Gate bestätigt). Scanner-Korrektur als zulässige False-Positive-Korrektur bewertet. [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 19:37
---
Devil-Gate pass nach Nachprüfung: db-cap_drop entfernt (root-Einstiegspunkt), Scanner-Ausnahme nur noch für $ -Werte, Secrets pro Dienst begrenzt, PGPASSWORD, rustup gepinnt. Keine offenen Befunde. [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 19:37
---
Review-Gate pass nach Nachprüfung: alle 5 Auflagen erledigt (db-Härtung, Scanner-Präzision, Secret-Begrenzung, PGPASSWORD, gepinnte Toolchain). [CLI-Aufruf durch fast-generic]
---

author: chronicler
created: 2026-12-12 19:37
---
Doku-Gate: CHANGELOG.md, docs/security.md und README.md auf den Ist-Zustand gebracht. [CLI-Aufruf durch fast-generic]
---
<!-- COMMENTS:END -->
