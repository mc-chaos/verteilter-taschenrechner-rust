---
id: TASK-86
title: gRPC ersetzt SOAP - SPECS-Delta und ADR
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
  - docs/index.md
type: feature
ordinal: 207000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Direktive des Menschen vom 2026-12-21: gRPC ersetzt das SOAP-Gateway. Die Architekturentscheidung wird per Supersede abgeloest; die Spezifikation und der Doku-Index werden nachgezogen. Bezug: docs/SPECS.md Abschnitt 4 (SOAP 1.1-Vertrag) und Abschnitt 3 (HTTP-Vertraege).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Neue ADR loest ADR-0001 fuer das SOAP-Gateway per Supersede ab und nennt die ausloesende Task-ID
- [ ] #2 ADR-0001 wird nicht still umgeschrieben und traegt einen Supersede-Hinweis auf die neue ADR
- [ ] #3 docs/SPECS.md Abschnitt 4 beschreibt den gRPC-Vertrag statt SOAP 1.1
- [ ] #4 Betroffene HTTP-Vertraege in docs/SPECS.md Abschnitt 3 sind auf das gRPC-Backend aktualisiert
- [ ] #5 PDR/ADR-Liste in docs/index.md ist nachgezogen
- [ ] #6 Geaenderte Doku-Dateien bestehen markdownlint und yamllint
<!-- AC:END -->
