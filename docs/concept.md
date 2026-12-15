# Konzeptdokument: Verteilter Taschenrechner (Rust)

[README.md](../README.md) → [docs/index.md](index.md) →
**concept.md**

Dieses Konzept beschreibt Zielbild und Umsetzung des
Ist-Zustands. Verbindlich bleiben [SPECS.md](SPECS.md),
[PROJECT.md](PROJECT.md) und [AGENTS.md](../AGENTS.md).

## Zielbild

Ein praxisnahes Referenzprojekt für verteilte Systeme:
Anonyme Nutzer rechnen in einer WebUI dezimalgenau; jeder
Rechenweg durchläuft REST, SOAP, Datenbank, Stream und
OpenTelemetry bis in ein Terminal. Das Projekt dient zugleich
als Übungsfeld für Spec-Driven Development, TDD und
Multi-Agent-Orchestrierung mit Rollen und Gate-Kette
([PROJECT.md](PROJECT.md#zweck)).

## Umsetzung (Ist-Zustand)

- **Fachlich:** Vier Operatoren (`+`, `-`, `*`, `/`),
  Dezimalarithmetik in `crates/calc-core`, Bereich ±10¹²,
  höchstens zehn Nachkommastellen, Division durch Null
  abgelehnt, Verlauf der letzten zehn Einträge.
- **Verteilt:** Sieben Container (WebUI, Frontend, Backend,
  PostgreSQL, Redis, Collector, `oteltui`) in drei Netzen
  (`edge_net`, `core_net`, `metrics_net`);
  nur die WebUI ist per Loopback erreichbar.
- **Ablauf:** REST außen, SOAP 1.1 innen, DB-Commit vor
  Redis-Publikation, Ergebnis per `XREAD` zurück
  ([data-flow.md](data-flow.md)).
- **Beobachtbar:** Durchgängiger Trace von Browser bis
  PostgreSQL, Collector-Pipeline, `oteltui` als Ansicht
  ([observability.md](observability.md)).
- **Abgesichert:** Gepinnte Images, non-root, schreib-
  geschützte Root-Dateisysteme, Limits und nur interne
  Dienste ([security-architecture.md](security-architecture.md)).
- **Governance:** Worktrees je Task, lokale Merges ohne
  Remote, Gate-Kette Test → Judge → Devil → Review →
  Dokumentation → Merge ([workflow.md](workflow.md)).

## Entscheidungen im Paket

- [adr-0001-rest-soap-rust-stack.md](adr-0001-rest-soap-rust-stack.md):
  REST/SOAP-Trennung, Rust-Workspace, Commit vor Publikation.
- [pdr-0001-anonymer-dezimalrechner.md](pdr-0001-anonymer-dezimalrechner.md):
  Dezimal statt Gleitkomma, anonym statt Konten.
- [threat-model.md](threat-model.md): Bedrohungen je
  Bestandteil inklusive benannter Restgrenzen.

## Nicht-Ziele und Grenzen

Keine Benutzerkonten, keine Mandantenfähigkeit, keine
freien Formelausdrücke ([PROJECT.md](PROJECT.md#ziele-und-scope)).
Der GitHub-Actions-Workflow spiegelt die lokalen Gates auf
GitHub (Remote `upstream`) und läuft bei Push und Pull
Request; die lokalen Gates bleiben maßgeblich.
Bekannte technische Grenzen des Ist-Zustands:
Rust-Anwendungstelemetrie wird erfasst und per OTLP/gRPC an den
Collector exportiert (`crates/calc-core/src/otlp.rs`); die DB-Host-Auth
ist per `POSTGRES_HOST_AUTH_METHOD=scram-sha-256` in `podman-compose.yml`
gepinnt; interne Collector-Strecken nutzen `tls.insecure`
([observability.md](observability.md),
[security-architecture.md](security-architecture.md)).

## Nachweis

Fachvertrag und Erfolgskriterien stehen in
[SPECS.md](SPECS.md) und [PROJECT.md](PROJECT.md);
Teststrategie in [testing.md](testing.md); die
M10-Abnahmevorbereitung in [abnahme.md](abnahme.md).
Dieses Paket (AC4, `TASK-11.4`) ersetzt keine Abnahme durch
einen Menschen.
