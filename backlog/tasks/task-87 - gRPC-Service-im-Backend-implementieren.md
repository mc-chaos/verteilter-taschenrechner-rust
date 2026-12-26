---
id: TASK-87
title: gRPC-Service im Backend implementieren
status: Done
assignee: []
created_date: '2026-12-21T20:28:00Z'
updated_date: '2026-12-26T04:37:48Z'
field_updated_at:
  content: '2026-12-26T04:37:15.017Z'
  status: '2026-12-26T04:37:48.129Z'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 208000
workflow_history:
  - at: '2026-12-26T04:37:15Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7]}
  - at: '2026-12-26T04:37:48Z'
    from: To Do
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Das Backend stellt die Berechnung als gRPC-Service bereit. Der Protobuf-Vertrag wird definiert; der Server lauscht auf dem Backend-Port. Die Worker-Anbindung bleibt unveraendert (DB-Commit vor Redis-Publish). Fehler werden auf die bisherigen Statuscodes abgebildet. Bezug: docs/SPECS.md Abschnitt 4 und Abschnitt 5.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Protobuf-Vertrag ist versioniert und im Repository abgelegt
- [x] #2 Backend stellt einen gRPC-Server auf dem Backend-Port bereit
- [x] #3 Worker-Anbindung bleibt unveraendert: DB-Commit vor Redis-Publish
- [x] #4 Fehler werden auf die bisherigen Statuscodes abgebildet
- [x] #5 scripts/cargo.sh fmt --all -- --check ist gruen
- [x] #6 scripts/cargo.sh clippy --workspace --all-targets -- -D warnings ist gruen
- [x] #7 scripts/cargo.sh test --workspace ist gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-26T04:23:05Z

---

Test-Gate PASS (Validator). Worktree M13/task-87-grpc-backend, HEAD 924177a, Arbeitsbaum vor Lauf sauber. Befehle und Exit-Status: scripts/cargo.sh fmt --all -- --check -> 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings -> 0; scripts/cargo.sh test --workspace -> 0 (52 bestanden, 0 failed); scripts/cargo.sh test --manifest-path tests/Cargo.toml -> 0 (alle Suites ok, 0 failed, 1 ignoriert; backend_grpc 9/9 bestanden); shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> 0; yamllint . -> 0; bats tests/unit -> 0 (177 ok, 0 not ok); scripts/doctor.sh -> 0 (Projektbasis gesund); markdownlint CHANGELOG.md README.md docs -> 0; python3 scripts/check-relative-links.py -> 0 (382 Links geprueft, 0 gebrochen). Kein Infrastrukturfehler aufgetreten. Rollen-Schreibhoheit fuer alle 5 Non-Merge-Commits seit Basis 44fd802 geprueft: 924177a governance (CHANGELOG.md, README.md, docs/*), 888c482 smith (Cargo.lock, proto/, services/backend/*, tests/Cargo.lock, tests/Cargo.toml), 12cca14 und a8f213b prover (tests/tests/backend_grpc.rs), f603c9b warden (.tools/rust-toolchain.Containerfile); keine Verstoesse. Logs: /tmp/opencode/task87-*.log.

---

author: paladin
created: 2026-12-26T04:24:51Z

---

FAIL — Paladin Review/Devil TASK-87. Must-Fix: gRPC-Pfad validiert calculation_id nicht als UUID (grpc.rs:155 -> domain.rs from_request ohne UUID-Pruefung; SOAP prueft sie in soap.rs:277). Folge: strukturell ungueltige ID wird mit status="accepted" angenommen statt INVALID_ARGUMENT (SPECS §4/§5), scheitert erst asynchron am $1::text::uuid-Cast. Fix: UUID-Pruefung in ValidatedCalculation::from_request ergaenzen (neuer CalcError::InvalidCalculationId, Meldung "calculation_id ist keine gueltige UUID.") oder direkt in grpc.rs, plus RED-Test Nicht-UUID -> INVALID_ARGUMENT. Should-Fix: Testluecke Nicht-UUID (backend_grpc.rs); Graceful-Shutdown asymmetrisch (gRPC ohne with_graceful_shutdown in main.rs, gering). Bestaetigt: Proto/SPECS-§4, 64-KiB-Grenze, Bearer-Auth typ=at+jwt/aud=backend/owner=sub, Fehlerabbildung, DB vor Publish, keine stillen Fallbacks/Secrets. Kommentar NICHT geschrieben (kein Shell-Zugriff des Pruefers).

---

author: validator
created: 2026-12-26T04:33:48Z

---

Test-Gate Re-Run PASS (Validator, HEAD a056ce8). Worktree M13/task-87-grpc-backend, HEAD a056ce8, Arbeitsbaum vor Lauf nur mit uncommitteter TASK-87-Datei (Kommentare). Befehle und Exit-Status: scripts/cargo.sh fmt --all -- --check -> 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings -> 0; scripts/cargo.sh test --workspace -> 0 (52 bestanden, 0 failed); scripts/cargo.sh test --manifest-path tests/Cargo.toml -> 0 (alle Suites ok, 206 passed, 0 failed, 1 ignoriert; backend_grpc 10/10 inkl. non_uuid_calculation_id_yields_invalid_argument_without_processing); shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> 0; yamllint . -> 0; bats tests/unit -> 0 (177 ok, 0 not ok); scripts/doctor.sh -> 0 (Projektbasis gesund); markdownlint CHANGELOG.md README.md docs -> 0; python3 scripts/check-relative-links.py -> 0 (382 Links geprueft, 0 gebrochen). Kein Infrastrukturfehler aufgetreten. Rollen-Schreibhoheit fuer alle 7 Non-Merge-Commits seit Basis 44fd802 geprueft: a056ce8 smith (Cargo.lock, crates/calc-core/, services/backend/, tests/Cargo.lock), edd0884 prover (tests/tests/backend_grpc.rs), 924177a governance (CHANGELOG.md, README.md, docs/*), 888c482 smith (Cargo.lock, proto/, services/backend/, tests/Cargo.lock, tests/Cargo.toml), 12cca14 und a8f213b prover (tests/tests/backend_grpc.rs), f603c9b warden (.tools/rust-toolchain.Containerfile); keine Verstoesse. Logs: /tmp/opencode/task87-rerun-*.log.

---

author: paladin
created: 2026-12-26T04:34:47Z

---

PASS — Paladin Re-Review TASK-87. Must-Fix #1 behoben: domain.rs validiert calculation_id als UUID (CalcError::InvalidCalculationId, Meldung "calculation_id ist keine gültige UUID."), gRPC lehnt Nicht-UUID synchron mit INVALID_ARGUMENT ab; SOAP-Pfad unveraendert (idempotente Doppelpruefung). Test non_uuid_calculation_id... ist wirksam (RED vor Fix, gueltige Operanden 1+2, order leer). Keine Regression (einziger exhaustiver CalcError-match ist Display, Variante ergaenzt; uuid =1.29.3 gepinnt, konsistent zu calc-core). Should-Fix #2 erledigt. Should-Fix #3 (gRPC ohne with_graceful_shutdown in main.rs) fuer TASK-87 zurueckgestellt, Follow-up TASK-88 — kein Must-Fix. Keine neuen Befunde.

---

author: chronicler
created: 2026-12-26T04:34:47Z

---

Doku-Votum: PASS (TASK-87). Geprueft: CHANGELOG.md, README.md, docs/architecture.md, docs/SPECS.md, docs/adr-0003-grpc-backend.md, docs/testing.md, docs/quality.md gegen Backend-Validierung (domain.rs, grpc.rs, error.rs) und tests/tests/backend_grpc.rs (Commits edd0884, a056ce8). Nachgezogen: UUID-Pruefung mit INVALID_ARGUMENT in CHANGELOG.md, docs/architecture.md, docs/SPECS.md; docs/testing.md nennt neuen Test und zehn Tests in backend_grpc.rs. README, ADR und Quality-Doku unveraendert. Kein Shell-/Backlog-CLI verfuegbar; daher kein Kommentar direkt hinterlegt.

---

author: judge
created: 2026-12-26T04:37:15Z

---

Judge-Votum: PASS. AC #1-#7 alle erfuellt: #1 Proto versioniert im Repo (proto/calculator.proto, Test proto_contract_is_versioned_and_matches_specs_section_4); #2 gRPC-Server auf Backend-Port 50051 (grpc.rs serve_grpc, main.rs grpc_bind_addr, Test config_defaults_grpc_port_50051...); #3 Worker-Anbindung unveraendert, DB-Commit vor Redis-Publish (grpc.rs:85 worker.process_one_owned, Test order [store, publish_result]); #4 Fehlerabbildung INVALID_ARGUMENT/UNAVAILABLE/RESOURCE_EXHAUSTED/UNAUTHENTICATED mit woertlichen Meldungen (grpc.rs:60-70, 155-166); #5 fmt gruen, #6 clippy gruen, #7 test --workspace gruen (52/0) plus tests/Cargo.toml (206/0, backend_grpc 10/10). Beweislage vollstaendig: Validator Test-Gate Re-Run PASS (HEAD a056ce8), Paladin Review/Devil PASS nach behobenem Must-Fix (UUID-Validierung domain.rs:37-39, CalcError::InvalidCalculationId error.rs:29-30, RED edd0884 -> GREEN a056ce8, bestaetigt via task87-uuid-red.log), Chronicler Doku PASS. Should-Fix #3 Graceful-Shutdown gRPC (main.rs ohne with_graceful_shutdown fuer gRPC) zurueckgestellt auf TASK-88, fuer TASK-87 vertretbar. Finaler HEAD a46e6c7 ist reiner Doku-Commit (CHANGELOG.md, docs/SPECS.md, docs/architecture.md, docs/testing.md): markdownlint Exit 0 (Log leer), Linkcheck 382/0 (task87-rerun-*-post-concurrent.log); Rust-Code zwischen a056ce8 und a46e6c7 unveraendert, daher Test-Gate auch fuer finalen HEAD ausreichend. Keine offenen Widersprueche, keine TODO/FIXME in geaenderten Quellen. Status bleibt To Do (Merge/Done durch fast-generic).

---
<!-- COMMENTS:END -->
