---
id: TASK-88
title: Frontend auf gRPC-Client umstellen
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
ordinal: 209000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Das Frontend nutzt statt des SOAP-Clients einen gRPC-Client zum Backend. Die REST-Vertraege nach aussen bleiben unveraendert; Timeouts (Connect 1.0 s und Read 2.0 s) und Fehlermeldungen bleiben erhalten. Bezug: docs/SPECS.md Abschnitt 3 und Abschnitt 4.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Frontend nutzt einen gRPC-Client zum Backend
- [ ] #2 REST-Vertraege nach aussen bleiben unveraendert
- [ ] #3 Timeout Connect 1.0 s bleibt erhalten
- [ ] #4 Timeout Read 2.0 s bleibt erhalten
- [ ] #5 Fehlermeldungen nach aussen bleiben unveraendert
- [ ] #6 scripts/cargo.sh test --workspace und scripts/cargo.sh test --manifest-path tests/Cargo.toml sind gruen
<!-- AC:END -->
