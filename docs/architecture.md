# Architektur

[README.md](../README.md) → [docs/index.md](index.md) → **architecture.md**

## Komponenten

Das Frontend verwendet den gRPC-Dienst für Berechnungsaufträge. Das Backend
stellt weiterhin sowohl gRPC als auch den SOAP-1.1-Endpunkt mit WSDL bereit;
der Frontend-Client ruft den SOAP-Endpunkt nicht mehr auf.

| Dienst | Verantwortung | Ports | Netz |
|---|---|---|---|
| `webui` | Statische WebUI mit Nginx; einziger Host-Port, TLS-Terminator | `8140` (TLS), intern `8080` nur Scrape | `edge_net`, `metrics_net`, `auth_net` |
| `frontend` | REST-API, BFF-Login, gRPC-Client, Redis-`XREAD`, Verlauf, OTLP-Gateway | `8000`, TCP-Relay `4317` | `edge_net`, `core_net`, `auth_net` |
| `backend` | SOAP- und gRPC-Service, Token-Prüfung, Worker, Redis-Publisher | SOAP `8001`, gRPC `50051` (ohne Host-Bindung) | `core_net`, `auth_net` |
| `db` | PostgreSQL-Speicher der Berechnungen und Monitoring-Zugriff | `5432` | `core_net` |
| `mq` | Redis Streams für Ergebnisse und Fehler | `6379` | `core_net` |
| `otel-collector` | OTLP-Receiver mit OIDC-Auth, Metriken, Filter und Export | `4317`, `4318`, `13133`, `8888` | teilt die Netze des `issuer-proxy` (`network_mode`) |
| `issuer-proxy` | TCP-Passthrough von `127.0.0.1:<WEBUI_PORT>` nach `rauthy:8443` ohne TLS-Terminierung; löst die OIDC-Discovery des Collectors auf | `<WEBUI_PORT>` (Loopback im gemeinsamen Netz-Namespace) | `core_net`, `metrics_net`, `auth_net` (DNS-Alias `otel-collector`) |
| `oteltui` | Terminal-Ansicht für Traces, Metriken und Logs | `4317` | `core_net` |
| `rauthy` | IdP (Login-Seite, OIDC, Rollen und Nutzer) | intern `8443` | `auth_net` |
| `step-ca` | Dev-CA für TLS-Leafs und interne HTTPS-Strecken | intern `9000` | `auth_net` |
| `migrate` | Einmaliger Migrationslauf vor Frontend/Backend | — | `core_net` |

Der Rust-Komponentenvertrag und die Crate-Aufteilung stehen in
[SPECS.md](SPECS.md#11-rust-stack). Der fachliche Vertrag bleibt unabhängig von
der Implementierung.

## Datenfluss

Vor der ersten Berechnung läuft die Anmeldung über die
Rauthy-Seite; das Frontend (BFF) hält die Session im
`HttpOnly`-Cookie und tauscht das Token für das Backend.
Jede Komponente prüft empfangene Tokens selbst, das
Backend erzwingt `owner=sub` serverseitig.

1. WebUI sendet `POST /api/calculate` als JSON an das Frontend.
2. Frontend validiert Operanden, vergibt eine UUIDv4 und sendet den Auftrag
    synchron per gRPC an das Backend.
3. Backend validiert den Auftrag, stellt einen Worker-Task ein und antwortet
    mit `status="accepted"`.
4. Worker berechnet das Ergebnis, committet den Datensatz zuerst in PostgreSQL
    und veröffentlicht ihn danach im Redis-Stream.
5. Frontend wartet mit `XREAD` auf das Stream-Ergebnis und antwortet der WebUI.
6. Die Historie wird unabhängig davon je Nutzer aus PostgreSQL
    gelesen: eigene neueste zehn (`user`) beziehungsweise Union der
    neuesten zehn je Nutzer, höchstens 30 Zeilen (`admin`).

Ein Wartefenster ohne Stream-Ergebnis wird mit Status
`timeout` persistiert (`504` zur WebUI).

Der Frontend-Client ruft
`calculator.v1.CalculatorService/SubmitCalculation` auf. Eine nicht als UUID
parsebare `calculation_id` weist der Backend-gRPC-Dienst vor der
Worker-Einreihung mit `INVALID_ARGUMENT` ab. `UNAVAILABLE`,
`RESOURCE_EXHAUSTED` und gRPC-Transport- oder Deadline-Fehler werden vom
Frontend als REST `502` mit dem aus Kompatibilitätsgründen erhaltenen
SOAP-Fehlerpräfix abgebildet.

Der Worker erlaubt standardmäßig 16 gleichzeitige Ausführungen und höchstens
128 angenommene, noch laufende Tasks. Ein volles Pending-Limit führt beim
gRPC-Aufruf zum Status `RESOURCE_EXHAUSTED`. Schlägt die Datenbank nach
gRPC-Annahme fehl, wird ein Fehler-Event publiziert und das Frontend antwortet
mit REST `502`.

Die Limits sind über `WORKER_MAX_CONCURRENCY` und `WORKER_MAX_PENDING`
konfigurierbar. Ergebnis- und Fehlerereignisse verwenden den Redis-Schlüssel
`calc:result:<calculation_id>`; jeder Stream ist auf einen Eintrag begrenzt und
läuft nach 60 Sekunden ab. Bei `SIGINT` oder `SIGTERM` fährt der Server
kontrolliert herunter und wartet auf laufende Worker-Tasks.

## Schnittstellen

Die öffentlichen HTTP-Verträge, Reihenfolgen, Statuscodes und Fehlertexte
sowie der gRPC-Vertrag sind in [SPECS.md](SPECS.md#3-http-verträge) und
[SPECS.md](SPECS.md#4-grpc-vertrag) verbindlich beschrieben.

- REST: `POST /api/calculate`, `GET /api/history`,
  `GET /api/results/{id}` (Fehlschläge einheitlich `404`),
  `GET /api/health`. Rechnen, Historie und Einzelabruf
  verlangen eine Session beziehungsweise ein gültiges Token.
- Liveness: `GET /healthz` auf Frontend und Backend.
- Auth über Nginx: `/auth/v1/` an Rauthy (Admin-Pfade
  `403`), `/auth/login`, `/auth/logout`, `/auth/callback`
  und `/login/oauth2/code/rauthy` an den BFF.
- Intern gRPC: `calculator.v1.CalculatorService/SubmitCalculation` gemäß
  `proto/calculator.proto`; h2c auf Port `50051`, ohne Host-Bindung. Das
  Backend hängt an `core_net` und `auth_net`.
- Browser-OTLP: POST-Routen `/otel/v1/traces`, `/otel/v1/metrics`,
  `/otel/v1/logs`. Nginx prüft das OTLP-Token nicht selbst, sondern reicht
  den `Authorization`-Header an das Frontend-Gateway durch. Die Pfade sind
  sessiongeschützt: anonym antwortet das Frontend mit `401` und einer
  `Bearer`-Challenge. Die OTLP-Receiver des Collectors prüfen die
  Produzenten-Tokens per OIDC (Audience `otlp-collector`); ungültige
  Telemetrie wird verworfen, während die Berechnung weiterläuft.

Ein gRPC-Aufruf authentifiziert sich mit dem Bearer-Token aus dem
Token-Exchange (`typ=at+jwt`, `aud=backend`); ein fehlender oder ungültiger
Token ergibt `UNAUTHENTICATED`. Die gRPC-Nachrichtengröße ist auf 64 KiB
begrenzt. TLS für interne Strecken ist separat offen.

## Datenmodell

Die Tabelle `calculations` enthält `id BIGSERIAL`, eindeutige UUID
`calculation_id`, beide Operanden als `NUMERIC(24, 10)`, Operator als
`VARCHAR(1)`, Ergebnis als `NUMERIC(36, 10)` und UTC-Zeitstempel
`TIMESTAMPTZ`. Constraints validieren Operator und Divisor. Seit
M11 kommen `owner_sub` (autoritative Identität aus dem Token),
`owner_name` (nur Anzeige) und `status` (`done`, `error` oder
`timeout`) hinzu; Schemaänderungen laufen über versionierte
Migrationen (`services/db/migrations/`), herrenlose Alt-Einträge
wurden `admin` zugeordnet. Für die Historie gilt der Index
`(owner_sub, created_at DESC, id DESC)`.
Das vollständige Schema steht unter [SPECS.md](SPECS.md#postgresql-schema-und-retention).

## Container und Betrieb

Der Compose-Stack hat vier Netze: `edge_net` enthält ausschließlich WebUI und
Frontend; `core_net` enthält Frontend, Backend, Datenbank, Redis, Collector und
`oteltui`; das interne `metrics_net` (`172.30.77.0/24`) enthält nur WebUI und
Collector für den `stub_status`-Scrape (`/nginx_status`, nur aus diesem Netz
erlaubt) und hat keinen Host-Port; das interne `auth_net` ohne Host-Port
enthält `rauthy`, `step-ca`, `webui`, `frontend`, `backend` und
`otel-collector`. Nur Nginx bindet einen
Loopback-Host-Port an den Host
(`WEBUI_PORT` aus `config/local-secrets.conf`, standardmäßig `8140`;
der bestätigte Port-Block ist `8140`–`8149`, aktuell wird `8140` verwendet.
Nginx lauscht intern auf `8140` TLS und zusätzlich auf `8080` nur
für den Scrape). Die `step-ca` stellt die Leaf-Zertifikate aus
(SANs `localhost` und `webui`); der `webui`-Entrypoint
erneuert sie per Renewal-Daemon.
Healthchecks,
Abhängigkeiten und Härtung: [SPECS.md](SPECS.md#6-container-topologie-und-härtung).

Der Init-Hook `services/db/01-init.sh` läuft nur beim ersten Start auf
einem leeren Datenverzeichnis des Named Volume `calc_pgdata`; auf
einem bestehenden Volume wird er nicht erneut ausgeführt. Fehlt dort
die `pg_otel`-Extension, die Monitoring-Rolle oder ihre
`pg_monitor`-Mitgliedschaft, bricht
`scripts/stack-up.sh` mit Verweis auf `scripts/stack-down.sh
--volumes` ab; dasselbe gilt, wenn der Login der Monitoring-Rolle
über TCP fehlschlägt. `--volumes` löscht unter anderem `calc_pgdata`,
danach startet der Stack mit frischer Datenbank neu.

Die WebUI bleibt unverändert statisch. Nginx reicht API-, Auth- und
festgelegte OTLP-Pfade weiter; übrige `/otel/`-Pfade erhalten `404`.

## Observability

OpenTelemetry exportiert Traces, Metriken und Logs über den Collector zu
`oteltui`. Der Frontend-Client übergibt den eingehenden `traceparent` als
gRPC-Metadatum; der Backend-gRPC-Handler übernimmt ihn derzeit nicht in den
Worker-Kontext. Daher ist der gRPC-Aufruf aktuell nicht durchgängig mit
Berechnung und Stream-Consume korreliert. Service-Namen, Spans, Instrumente,
Attribute und Pipeline stehen in [observability.md](observability.md).

## Entscheidungen

- Redis Streams bilden den asynchronen Ergebnisweg.
- REST außen, gRPC zwischen Frontend und Backend; der Backend-SOAP-Endpunkt
  bleibt zusätzlich bestehen, wird aber vom Frontend nicht mehr verwendet.
- DB-Commit vor Stream-Publikation ist verbindlich.
- Der Collector wird ausschließlich intern exponiert; WebUI und Frontend
  bilden das kontrollierte Gateway.

Details zu Modulaufteilung und Startup-Verhalten sind unter
[SPECS.md](SPECS.md#13-nicht-festgelegte-details) eingeordnet.

## Vertiefung (M10, AC4)

- [architecture-diagrams.md](architecture-diagrams.md) —
  getrennte Zeichnungen für Infrastruktur und Services.
- [data-flow.md](data-flow.md) — Ende-zu-Ende-Fluss als
  Sequenzdiagramm mit Fehlerfällen.
- [process-components.md](process-components.md) — Prozesse,
  Komponenten und Lebenszyklus im Betrieb.

## Stand der Beschreibung

Komponenten-Tabelle und OTLP-Kette sind gegen den bestätigten Ist-Stand
abgeglichen (`podman-compose.yml`,
`services/otel/otel-collector-config.yaml`,
`services/webui/nginx.conf`). Auslösende Befunde der Validierung:

- `issuer-proxy` fehlte in der Komponenten-Tabelle; Collector und Proxy
  teilen den Netz-Namespace: `TASK-54.2.1`.
- OTLP-Kette: `TASK-54.1.1` F-10 (Nginx prüft das OTLP-Token nicht selbst,
  reicht `Authorization` nur durch) und `TASK-55.2.1` (OIDC-Auth der
  OTLP-Receiver, Audience `otlp-collector`).
- `WEBUI_PORT`: `TASK-51.1.1` F1. Der Container-Port ist fest `8140`; ein
  lokal abweichender Host-Port (`config/local-secrets.conf`) ist
  Konfiguration, keine Fehlbeschreibung.
