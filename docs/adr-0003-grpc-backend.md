# ADR-0003: gRPC statt SOAP für den Backend-Aufruf

[README.md](../README.md) → [docs/index.md](index.md) →
**adr-0003-grpc-backend.md**

- **Status:** akzeptiert und umgesetzt; Backend-gRPC (`TASK-87`) und
  Frontend-Client (`TASK-88`)
- **Datum:** 2026-12-21
- **Autor:** `governance`
- **Auslösender Task:** `TASK-86`
- **Supersedes:** [ADR-0001](adr-0001-rest-soap-rust-stack.md)

## Kontext

Die Direktive des Menschen vom 2026-12-21 ersetzt das SOAP-Gateway zwischen
Frontend und Backend durch gRPC. Die öffentlichen REST-Verträge und der
asynchrone Berechnungsablauf bleiben erhalten. ADR-0001 dokumentiert die
frühere SOAP-Entscheidung und wird hiermit ausdrücklich abgelöst, nicht
rückwirkend umgeschrieben.

Der Backend-gRPC-Dienst und der Frontend-Client sind umgesetzt. Das Frontend
verwendet gRPC für Berechnungsaufträge; der Backend-SOAP-Endpunkt mit WSDL
bleibt als zusätzlicher Endpunkt bestehen. Diese ADR und Abschnitt 4 der
[Spezifikation](SPECS.md#4-grpc-vertrag) beschreiben den aktiven gRPC-Vertrag
und die REST-Abbildung.

## Optionen

- SOAP 1.1 zwischen Frontend und Backend beibehalten.
- SOAP-Gateway durch gRPC ersetzen und REST/JSON als öffentliche
  Frontend-Schnittstelle beibehalten.

## Auswahl

Die zweite Option wird gewählt:

- Protobuf-Schema: `proto/calculator.proto`, proto3, Paket `calculator.v1`.
- Dienst: `CalculatorService` mit unärem RPC
  `SubmitCalculation(SubmitCalculationRequest) returns
  (SubmitCalculationResponse)`.
- Die Anfrage hat die Felder `string calculation_id = 1`,
  `string operand_a = 2`, `string operator = 3` und `string operand_b = 4`.
  Die Antwort hat `string calculation_id = 1` und `string status = 2`;
  bei Annahme ist `status` gleich `"accepted"`.
- Transport: gRPC über HTTP/2 mit h2c auf Port `50051` in den Backend-
  Container-Netzen, ohne Host-Port-Bindung. `GET /healthz` bleibt
  HTTP auf Port `8001`. TLS für interne Strecken ist eine separate offene
  Entscheidung.
- Der Aufruf verwendet den Bearer-Token aus dem Token-Exchange mit
  `typ=at+jwt` und `aud=backend`. Ein fehlender oder ungültiger Token ergibt
  `UNAUTHENTICATED`; eine gesonderte REST-Abbildung dieses Fehlers ist nicht
  festgelegt.
- Das Größenlimit von 64 KiB für eine gRPC-Nachricht bleibt bestehen.
- Der asynchrone Ablauf bleibt unverändert: Annahme durch das Backend,
  Berechnung durch den Worker, DB-Commit vor Redis-Publikation und
  Ergebnisabholung über Redis.

## Fehlerabbildung

- Validierungs- und Strukturfehler ergeben `INVALID_ARGUMENT` mit deutschem
  Validierungstext. Das Frontend antwortet nach außen mit REST `422` und
  `Das Backend hat die Berechnung abgelehnt: {Text}`.
- Ein nicht initialisierter Worker ergibt `UNAVAILABLE` mit
  `Der Berechnungsdienst ist nicht initialisiert.`. Das Frontend antwortet
  nach außen mit REST `502` und dem bisherigen SOAP-Fehlerpräfix.
- Ein erreichtes Pending-Limit ergibt `RESOURCE_EXHAUSTED` mit
  `Der Berechnungsdienst ist ausgelastet; bitte später erneut versuchen.`.
  Das Frontend antwortet nach außen mit REST `502` und dem bisherigen
  SOAP-Fehlerpräfix.
- Transport- und Deadline-Fehler ergeben nach außen REST `502` mit
  `Der SOAP-Aufruf an das Backend ist fehlgeschlagen: {Fehlertext}`.

Die nach außen sichtbaren REST-Statuscodes und Meldungstexte bleiben bewusst
unverändert. Insbesondere bleibt `SOAP` im Präfix für Transport- und
Deadline-Fehler aus Kompatibilitätsgründen erhalten.

## Begründung

gRPC mit einem versionierten Protobuf-Vertrag ersetzt den internen
SOAP-/WSDL-Vertrag, ohne die öffentliche REST-Schnittstelle oder den
asynchronen Datenfluss zu ändern. Die getrennte Backend-Kommunikation bleibt
auf die Backend-Container-Netze begrenzt und erhält dieselbe Token-Prüfung.
Eine Änderung der äußeren REST-Fehlertexte würde die bestehende Kompatibilität
brechen und ist nicht Teil dieser Entscheidung.

## Konsequenzen

- ADR-0001 bleibt als Entscheidungsnachweis für die frühere SOAP-Architektur
  erhalten und trägt einen Supersede-Verweis auf diese ADR.
- Abschnitt 4 der [Spezifikation](SPECS.md#4-grpc-vertrag) ist die maßgebliche
  Beschreibung des gRPC-Zielvertrags; Abschnitt 3 hält die unveränderten
  REST-Fehlerverträge fest.
- SOAP/WSDL ist nicht mehr der Frontend-Backend-Aufrufvertrag. Die
  Backend-SOAP-Routen und ihr XML-Parser bleiben im Quellstand zusätzlich
  vorhanden; für diesen Legacy-Endpunkt gelten weiterhin die
  XXE-/DOCTYPE-Schutzanforderungen.
- Der Frontend-Client bildet gRPC-Validierungs- und Transportfehler auf die
  festgelegten REST-Statuscodes und Meldungstexte ab. Die öffentliche
  REST-Schnittstelle wird dadurch nicht geändert.
- Der Client sendet `traceparent` als gRPC-Metadatum; der Backend-gRPC-Handler
  übernimmt es derzeit nicht in den Worker-Kontext. Eine durchgängige
  Trace-Propagation ist damit nicht umgesetzt.
