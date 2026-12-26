# ADR-0001: REST außen, SOAP innen, Rust-Workspace

[README.md](../README.md) → [docs/index.md](index.md) →
**adr-0001-rest-soap-rust-stack.md**

Vorlage: [templates/adr.md](templates/adr.md). Dieses Dokument
hält die Entscheidung fest und beschreibt den im Repository
bestätigten Ist-Zustand; die tragende Spezifikation ist
[SPECS.md](SPECS.md).

- **Status:** superseded durch [ADR-0003](adr-0003-grpc-backend.md)
- **Datum:** 2026-12-13
- **Autor:** `governance`, Task `TASK-11.4.1`
- **Auslösender Task:** `TASK-11.4.1`

> Diese ADR dokumentiert die frühere SOAP-Entscheidung. Die Direktive vom
> 2026-12-21 ersetzt den SOAP-Aufruf durch gRPC; maßgeblich ist
> [ADR-0003](adr-0003-grpc-backend.md). Der übrige Inhalt bleibt als
> Entscheidungsverlauf unverändert.

## Kontext

Der Taschenrechner ist verteilt: Browser, WebUI, Frontend, Backend,
PostgreSQL, Redis und Collector laufen in getrennten Containern
(`podman-compose.yml`, sieben Dienste, siehe
[architecture-diagrams.md](architecture-diagrams.md)).
Zu entscheiden waren die Protokollaufteilung außen/innen, die
Sprach- und Workspace-Struktur sowie die Reihenfolge von
Persistenz und Ergebnis-Publikation. Die damaligen Verträge stehen in
[SPECS.md](SPECS.md#3-http-verträge) und
[SPECS.md](SPECS.md#11-rust-stack); Abschnitt 4 wurde durch
[ADR-0003](adr-0003-grpc-backend.md) abgelöst. Der aktuelle
Backend-Vertrag steht in [SPECS.md](SPECS.md#4-grpc-vertrag).

## Optionen

- Nur REST durchgehend, von der WebUI bis ins Backend.
- Nur SOAP durchgehend, auch zwischen Browser und Frontend.
- Gemischt: REST/JSON außen, SOAP 1.1 zwischen Frontend und Backend.
- Ein einzelnes Binärprogramm statt mehrerer Dienste und Crate.
- Rust-Workspace mit gemeinsamem Domänenkern
  (`crates/calc-core`) und getrennten Diensten für Backend und
  Frontend (Ist-Zustand in `Cargo.toml`).

## Auswahl

Es gilt die gemischte Variante im Rust-Workspace:

- `POST /api/calculate` ist die öffentliche REST-Schnittstelle
  des Frontends (Port `8000`).
- Das Frontend ruft das Backend synchron per SOAP 1.1 an
  (`POST /ws/calculator`, Port `8001`, WSDL unter
  `GET /ws/calculator.wsdl`).
- `calc-core` enthält Dezimaldomäne, Validierung und das
  SOAP-Protokoll; `services/backend` und `services/frontend`
  sind getrennte Binärprogramme auf diesem Kern.
- Der Worker schreibt zuerst nach PostgreSQL und publiziert
  erst nach dem Commit in den Redis-Stream
  ([SPECS.md](SPECS.md#5-asynchroner-ablauf-und-datenhaltung)).

## Begründung

REST/JSON hält die Browser-Schnittstelle einfach und ohne
XML-Parsing im Browser. SOAP 1.1 zwischen Frontend und Backend
erfüllt die geforderte zweite Protokollgrenze mit eigenem
Vertrag (Envelope, Namespace, WSDL, Faults). Der gemeinsame
Kern `calc-core` verhindert, dass Validierung und Dezimalregeln
in Frontend und Backend auseinanderlaufen. Die
Commit-vor-Publikation-Reihenfolge stellt sicher, dass der
Verlauf lesbar ist, sobald das Frontend das Ergebnis aus dem
Stream erhalten hat.

## Konsequenzen

- Frontend und Backend müssen denselben Domänenvertrag aus
  `calc-core` und [SPECS.md](SPECS.md) einhalten; Änderungen
  am SOAP-Vertrag sind Spec-Änderungen.
- Fehlerfälle sind je Protokollgrenze festgelegt:
  SOAP `503` bei vollem Worker-Pending, HTTP `502` bei
  DB-Fehler nach Annahme, HTTP `504` bei Stream-Timeout.
- Die Aufteilung erzwingt Container- und Netztrennung
  (`edge_net`/`core_net`) und die OTLP-Weiterleitung über das
  Frontend-Gateway; Details stehen in
  [security-architecture.md](security-architecture.md).
- Die Rust-Anwendungstelemetrie wird in-process erfasst und
  zusätzlich per OTLP/gRPC exportiert (`crates/calc-core/src/otlp.rs`;
  [observability.md](observability.md)).
