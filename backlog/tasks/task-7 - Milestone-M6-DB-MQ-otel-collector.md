---
id: TASK-7
title: '[Milestone] M6 DB + MQ + otel-collector'
status: Done
assignee: []
created_date: '2026-12-12 12:41'
updated_date: '2026-12-13 00:05'
labels: []
dependencies: []
type: task
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Datenbank, Message Queue und OTel-Collector integrieren.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-13 00:04
---
M6 abgeschlossen: pg_otel-Extension im Init-Hook, idempotentes Monitor-Passwort, Fail-fast in stack-up.sh bei fehlender Extension/Rolle/TCP-Login auf bestehendem Volume, echter Container-Starttest. Task hat keine Abnahmekriterien.
---

author: validator
created: 2026-12-13 00:04
---
Test-Gate PASS auf 0ffdebb: fmt Exit 0, clippy -D warnings Exit 0, cargo test --workspace Exit 0, cargo test tests/Cargo.toml 126 passed, shellcheck Exit 0, bats 54/54, git diff --check Exit 0. [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-13 00:04
---
Review-Gate: pass auf 899418c; Delta fail-mit-Auflagen auf b517609 (Socket-trust statt TCP-Auth, kein --network none, tautologischer Stub, fehlendes tmp-Verzeichnis); final pass auf 0ffdebb. Nicht blockierend: Host-Auth-Methode im Stack nicht gepinnt, pg_monitor-Zugehoerigkeit nicht zur Laufzeit geprueft. [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-13 00:04
---
Devil-Gate: mehrfach fail-mit-Auflagen (bestehendes Volume ohne Extension/Rolle/Passwort-Update, Login ueber Socket-trust, fehlender echter Starttest, mktemp ohne mkdir); alle Auflagen in 899418c..0ffdebb geschlossen; final pass auf 0ffdebb. [CLI-Aufruf durch fast-generic]
---

author: chronicler
created: 2026-12-13 00:04
---
Doku: CHANGELOG um M6-Beitraege ergaenzt; architecture.md (Init-Hook nur auf leerem Volume, Reset-Pfad), observability.md (Laufzeitpruefung ohne pg_monitor), security.md (Host-Auth nicht gepinnt), testing.md (drei neue Bats-Dateien). [CLI-Aufruf durch fast-generic]
---
<!-- COMMENTS:END -->
