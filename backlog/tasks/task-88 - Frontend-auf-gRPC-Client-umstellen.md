---
id: TASK-88
title: Frontend auf gRPC-Client umstellen
status: Done
assignee: []
created_date: '2026-12-21T20:28:00Z'
updated_date: '2026-12-26T05:37:14Z'
field_updated_at:
  content: '2026-12-26T05:36:27.941Z'
  status: '2026-12-26T05:37:14.596Z'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 209000
workflow_history:
  - at: '2026-12-26T05:36:15Z'
    checked: {ac: [1, 2, 3, 4, 5, 6]}
  - at: '2026-12-26T05:37:14Z'
    from: To Do
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Das Frontend nutzt statt des SOAP-Clients einen gRPC-Client zum Backend. Die REST-Vertraege nach aussen bleiben unveraendert; Timeouts (Connect 1.0 s und Read 2.0 s) und Fehlermeldungen bleiben erhalten. Bezug: docs/SPECS.md Abschnitt 3 und Abschnitt 4.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Frontend nutzt einen gRPC-Client zum Backend
- [x] #2 REST-Vertraege nach aussen bleiben unveraendert
- [x] #3 Timeout Connect 1.0 s bleibt erhalten
- [x] #4 Timeout Read 2.0 s bleibt erhalten
- [x] #5 Fehlermeldungen nach aussen bleiben unveraendert
- [x] #6 scripts/cargo.sh test --workspace und scripts/cargo.sh test --manifest-path tests/Cargo.toml sind gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-26T05:26:24Z

---

Test-Gate PASS (Validator, HEAD 84b17d3). Worktree M13/task-88-grpc-frontend-client, HEAD 84b17d3, Arbeitsbaum vor Lauf sauber. Befehle und Exit-Status: scripts/cargo.sh fmt --all -- --check -> 0; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings -> 0; scripts/cargo.sh test --workspace -> 0 (52 bestanden, 0 failed); scripts/cargo.sh test --manifest-path tests/Cargo.toml -> 0 (213 passed, 0 failed, 1 ignoriert; backend_grpc 11/11, frontend_grpc_client 13/13); shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> 0; yamllint . -> 0; bats tests/unit -> 0 (177 ok, 0 not ok); scripts/doctor.sh -> 0 (Projektbasis gesund); markdownlint CHANGELOG.md README.md docs -> 0; python3 scripts/check-relative-links.py -> 0 (382 Links geprueft, 0 gebrochen). Kein Infrastrukturfehler aufgetreten. Rollen-Schreibhoheit fuer alle 3 Non-Merge-Commits seit Basis efed596 geprueft: 84b17d3 warden (podman-compose.yml), b143a52 smith (Cargo.lock, services/backend/src/*, services/frontend/* inkl. geloeschter services/frontend/src/soap_client.rs, tests/Cargo.lock), 62d64ce prover (tests/tests/*, tests/unit/compose_stack.bats); keine Verstoesse. Logs: /tmp/opencode/task88-*.log.

---

author: paladin
created: 2026-12-26T05:28:09Z

---

PASS — Paladin Review/Devil TASK-88 (HEAD 84b17d3, Basis efed596). Kein Must-Fix. AC #1 gRPC-Client: GrpcBackendClient spricht calculator.v1.CalculatorService ueber h2c Port 50051 an (build.rs, Containerfile mit protobuf-compiler, .containerignore schliesst proto/ nicht aus). AC #2 REST-Vertraege/Statuscodes/Meldungen unveraendert, SOAP-Praefix und Dienstname SOAP-Client bleiben. AC #3/#4 Timeouts: CONNECT_TIMEOUT 1s via Endpoint::connect_timeout, READ_TIMEOUT 2s via Request::set_timeout, Konstanten-Pin + Verhaltenstests (Slow-Server 5s -> Transportfehler <3s). AC #5 Fehlermeldungen: INVALID_ARGUMENT -> Rejected -> 422 "Das Backend hat die Berechnung abgelehnt: {Text}"; UNAVAILABLE/RESOURCE_EXHAUSTED/Transport/Deadline -> 502 mit SOAP-Praefix und woertlichem Backend-Text; 64-KiB-Kuerzung UTF-8-sicher. AC #6 Tests wirksam (tonic-Fake-Server, rohes h2c, 5-s-Sleep). Sicherheit: Bearer-Token nur als authorization-Metadatum, nie geloggt, Debug redigiert; kein anonymer Rechenpfad in Produktion; keine stillen Fallbacks; Echo-/Status-Pruefung; 64-KiB-Limit; kein Host-Port; Graceful Shutdown (serve_grpc delegiert an serve_grpc_with_shutdown, main.rs verdrahtet, worker.shutdown drainiert). Hinweise (nicht blockierend): h2c-Klartext des Bearer-Tokens ist dokumentierte offene Entscheidung (TLS intern, SPECS §4); veraltete Codemap-Referenzen (services/frontend/codemap.md, services/frontend/src/codemap.md nennen noch SoapClient/HttpSoapClient/SoapError) werden in Orchestrator-Hoheit separat nachgezogen. Kein Shell-Tool beim Pruefer.

---

author: chronicler
created: 2026-12-26T05:33:06Z

---

Doku-Votum: PASS (TASK-88, HEAD 7cf6433, Doku-Commit bfc1c73). Pruefumfang: README, Changelog sowie einschlaegige Architektur-, Spezifikations- und Observability-Abschnitte gegen grpc_client.rs, Frontend-config.rs, Backend-grpc.rs und podman-compose.yml abgeglichen. Befunde korrekt dokumentiert: (a) Client sendet traceparent als gRPC-Metadatum, Backend-Handler reicht None an den Worker weiter -> kein Worker-Trace-Kontext/Span-Link fuer diesen Weg; (b) Compose setzt BACKEND_GRPC_URL, Config::from_env liest backend_grpc_url, Compose-Wert greift nicht, eingebauter Default entspricht demselben Endpunkt. Keine zwingende Doku-Korrektur. Kein Shell-/Backlog-CLI beim Pruefer.

---

author: judge
created: 2026-12-26T05:36:27Z

---

Votum: PASS — Judge-Gate TASK-88 (HEAD 7cf6433, Basis efed596).

AC-Bewertung:
#1 erfuellt — GrpcBackendClient (services/frontend/src/grpc_client.rs) spricht calculator.v1.CalculatorService ueber h2c Port 50051 (tonic/prost; build.rs kompiliert proto/calculator.proto; Containerfile fuehrt protobuf-compiler aus); soap_client.rs entfernt, main.rs verdrahtet den BackendClient.
#2 erfuellt — REST-Routen und Statuscodes unveraendert (services/frontend/src/api.rs); SPECS §3 Fehlertabelle und SOAP-Praefix bleiben; frontend_contract/frontend_service_edges/frontend_auth gruen.
#3 erfuellt — CONNECT_TIMEOUT = 1s via Endpoint::connect_timeout (grpc_client.rs:18,40).
#4 erfuellt — READ_TIMEOUT = 2s via Request::set_timeout (grpc_client.rs:20,70).
#5 erfuellt — INVALID_ARGUMENT -> Rejected -> 422 "Das Backend hat die Berechnung abgelehnt: {Text}"; UNAVAILABLE/RESOURCE_EXHAUSTED/Transport/Deadline -> 502 mit SOAP-Praefix und woertlichem Backend-Text (map_status grpc_client.rs:93, api.rs:595-607, 64-KiB-Kuerzung UTF-8-sicher).
#6 erfuellt — Test-Gate PASS auf 84b17d3 (Workspace 52 bestanden; Tests 213 bestanden, 1 ignoriert; frontend_grpc_client 13/13, backend_grpc 11/11).

Beweislage vollstaendig: Validator (Test) PASS auf 84b17d3; Paladin (Review/Devil) PASS auf 84b17d3; Chronicler (Doku) PASS auf 7cf6433. Test-Gate reicht fuer den finalen HEAD: git diff 84b17d3..HEAD zeigt ausschliesslich docs/*.md, README.md, CHANGELOG.md und codemap.md, kein Rust-Code, keine Manifeste, keine Tests. markdownlint (Exit 0) und Linkcheck (382 Links, 0 gebrochen) auf dem finalen HEAD wurden vom Judge selbst verifiziert.

Befunde (a)/(b): beide dokumentiert, kein AC verletzt, kein stiller Fehler — akzeptabel fuer TASK-88.
(a) traceparent wird als gRPC-Metadatum gesendet, der Backend-gRPC-Handler liest es nicht aus und ruft den Worker mit traceparent=None auf (grpc.rs:86). In SPECS §7 (Zeilen 574-579) und docs/observability.md (Zeilen 13-17, 46-50) als Ist-Zustand dokumentiert; kein Trace-/Span-Link ueber diesen Weg.
(b) Compose setzt BACKEND_GRPC_URL (gross), Config::from_env liest backend_grpc_url (klein, config.rs:97); der Compose-Wert greift nicht, der eingebaute Default http://backend:50051 ist identisch. In SPECS §4 (Zeilen 246-253) dokumentiert.

Follow-up-Hinweis (nicht blockierend, empfohlen als Folge-Task): (1) traceparent im Backend-gRPC-Handler auslesen und an den Worker weiterreichen (Span-Link/Worker-Trace-Kontext); (2) Env-Var-Schreibweise Compose/Frontend angleichen (BACKEND_GRPC_URL -> backend_grpc_url) oder Config umstellen, damit der Compose-Wert tatsaechlich wirkt.

---
<!-- COMMENTS:END -->
