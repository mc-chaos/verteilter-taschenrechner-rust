---
id: TASK-87
title: gRPC-Service im Backend implementieren
status: To Do
assignee: []
created_date: '2026-12-21 20:28'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 208000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Das Backend stellt die Berechnung als gRPC-Service bereit. Der Protobuf-Vertrag wird definiert; der Server lauscht auf dem Backend-Port. Die Worker-Anbindung bleibt unveraendert (DB-Commit vor Redis-Publish). Fehler werden auf die bisherigen Statuscodes abgebildet. Bezug: docs/SPECS.md Abschnitt 4 und Abschnitt 5.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Protobuf-Vertrag ist versioniert und im Repository abgelegt
- [ ] #2 Backend stellt einen gRPC-Server auf dem Backend-Port bereit
- [ ] #3 Worker-Anbindung bleibt unveraendert: DB-Commit vor Redis-Publish
- [ ] #4 Fehler werden auf die bisherigen Statuscodes abgebildet
- [ ] #5 scripts/cargo.sh fmt --all -- --check ist gruen
- [ ] #6 scripts/cargo.sh clippy --workspace --all-targets -- -D warnings ist gruen
- [ ] #7 scripts/cargo.sh test --workspace ist gruen
<!-- AC:END -->
