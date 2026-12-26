---
id: TASK-86
title: gRPC ersetzt SOAP - SPECS-Delta und ADR
status: To Do
assignee: []
created_date: '2026-12-21T20:28:00Z'
updated_date: '2026-12-26T01:58:52Z'
field_updated_at:
  content: '2026-12-26T01:58:52.964Z'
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

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-26T01:52:37Z

---

Test-Gate PASS: python3 scripts/check-relative-links.py Exit 0 (379 Links geprueft, 0 gebrochen); markdownlint docs Exit 0; git diff --check b0679ad~1..b0679ad Exit 0; Worktree sauber (status --porcelain leer).

---

author: paladin
created: 2026-12-26T01:58:52Z

---

PASS (Review/Devil, paladin) — gRPC-Zielvertrag in SPECS §4 und ADR-0003 vollständig/konsistent (Proto-Felder, CalculatorService/SubmitCalculation, Port 50051 h2c, UNAUTHENTICATED, 64-KiB, DB-Commit vor Stream, Fehlerabbildung auf unveränderte REST-Codes/-texte). ADR-0001 korrekt superseded statt umgeschrieben. Should-Fix vor Merge: Fehlertext "spaeter" → "später" (SPECS.md:288, adr-0003:65; Quelltext server.rs:30/worker.rs:61 nutzt Umlaut). Minor: security.md gRPC-Abschnitt ohne TASK-88-Caveat und XML/SOAP-Härtung entfernt (security.md:118-125); concept.md/simplification.md veraltete SOAP-Verweise. Keine Secrets, keine Löschungen.

---
<!-- COMMENTS:END -->
