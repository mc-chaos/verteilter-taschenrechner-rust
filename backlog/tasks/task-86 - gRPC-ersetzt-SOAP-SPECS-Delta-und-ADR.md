---
id: TASK-86
title: gRPC ersetzt SOAP - SPECS-Delta und ADR
status: Done
assignee: []
created_date: '2026-12-21T20:28:00Z'
updated_date: '2026-12-26T02:04:46Z'
field_updated_at:
  content: '2026-12-26T02:04:46.214Z'
  status: '2026-12-26T02:04:46.214Z'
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
workflow_history:
  - at: '2026-12-26T02:03:39Z'
    checked: {ac: [1, 2, 3, 4, 5, 6]}
  - at: '2026-12-26T02:04:46Z'
    from: To Do
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Direktive des Menschen vom 2026-12-21: gRPC ersetzt das SOAP-Gateway. Die Architekturentscheidung wird per Supersede abgeloest; die Spezifikation und der Doku-Index werden nachgezogen. Bezug: docs/SPECS.md Abschnitt 4 (SOAP 1.1-Vertrag) und Abschnitt 3 (HTTP-Vertraege).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Neue ADR loest ADR-0001 fuer das SOAP-Gateway per Supersede ab und nennt die ausloesende Task-ID
- [x] #2 ADR-0001 wird nicht still umgeschrieben und traegt einen Supersede-Hinweis auf die neue ADR
- [x] #3 docs/SPECS.md Abschnitt 4 beschreibt den gRPC-Vertrag statt SOAP 1.1
- [x] #4 Betroffene HTTP-Vertraege in docs/SPECS.md Abschnitt 3 sind auf das gRPC-Backend aktualisiert
- [x] #5 PDR/ADR-Liste in docs/index.md ist nachgezogen
- [x] #6 Geaenderte Doku-Dateien bestehen markdownlint und yamllint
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

author: judge
created: 2026-12-26T02:03:39Z

---

Judge: PASS — AC1: neue ADR docs/adr-0003-grpc-backend.md:9-10 nennt Ausloeser TASK-86 und Supersedes ADR-0001. AC2: ADR-0001 nicht umgeschrieben, Status 'superseded durch ADR-0003' + Hinweis (docs/adr-0001-rest-soap-rust-stack.md:11,16-19). AC3: docs/SPECS.md Abschnitt 4 '## 4. gRPC-Vertrag' mit Proto-Schema CalculatorService/SubmitCalculation (SPECS.md:230-289). AC4: Abschnitt 3 HTTP-Fehler referenzieren gRPC INVALID_ARGUMENT/UNAVAILABLE/RESOURCE_EXHAUSTED (SPECS.md:141-142). AC5: docs/index.md:35-37 fuehrt ADR-0003 mit TASK-86 und Supersede-Hinweis; :57 vermerkt ADR-0001 abgeloest. AC6: alle geaenderten Dateien der drei Commits sind .md (kein YAML → yamllint leer); markdownlint 0.49.1 ueber die 17 geaenderten Doku-Dateien Exit 0 (lokal nachgeprueft); Validator-Votum bestaetigt markdownlint docs Exit 0. yamllint laeuft im CI als 'yamllint .' (.github/workflows/ci.yml:62-63), betrifft aber keine geaenderten YAML-Dateien.

---

author: fast-generic
created: 2026-12-26T02:04:46Z

---

Merged: gRPC-Vertrag/ADR-0003 (TASK-86). Gates gruen.

---
<!-- COMMENTS:END -->
