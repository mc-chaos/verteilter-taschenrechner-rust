# Architektur

[README.md](../README.md) → [docs/index.md](index.md) → **architecture.md**

## Komponenten

| Dienst | Verantwortung | Ports | Netz |
|---|---|---|---|
| `webui` | Statische HTML-, CSS- und JavaScript-Oberfläche mit Nginx; einziger Host-Port | `8080` | `edge_net`, `metrics_net` |
| `frontend` | REST-API, SOAP-Client, Redis-`XREAD`, PostgreSQL-Verlauf und OTLP-Gateway | `8000`, TCP-Relay `4317` | `edge_net`, `core_net` |
| `backend` | SOAP-1.1-Server, WSDL, asynchroner Worker und Redis-Publisher | `8001` | `core_net` |
| `db` | PostgreSQL-Speicher der Berechnungen und Monitoring-Zugriff | `5432` | `core_net` |
| `mq` | Redis Streams für Ergebnisse und Fehler | `6379` | `core_net` |
| `otel-collector` | OTLP-Receiver, PostgreSQL-/Redis-/Nginx-Metriken, Filter und Export | `4317`, `4318`, `13133`, `8888` | `core_net`, `metrics_net` |
| `oteltui` | Terminal-Ansicht für Traces, Metriken und Logs | `4317` | `core_net` |

Der Rust-Komponentenvertrag und die Crate-Aufteilung stehen in
[SPECS.md](SPECS.md#11-rust-stack). Der fachliche Vertrag bleibt unabhängig von
der Implementierung.

## Datenfluss

1. WebUI sendet `POST /api/calculate` als JSON an das Frontend.
2. Frontend validiert Operanden, vergibt eine UUIDv4 und sendet den Auftrag
    synchron über SOAP 1.1 an das Backend.
3. Backend validiert den SOAP-Auftrag, stellt einen Worker-Task ein und
    antwortet mit HTTP `202 Accepted`.
4. Worker berechnet das Ergebnis, committet den Datensatz zuerst in PostgreSQL
    und veröffentlicht ihn danach im Redis-Stream.
5. Frontend wartet mit `XREAD` auf das Stream-Ergebnis und antwortet der WebUI.
6. Die letzten zehn Datensätze werden unabhängig davon direkt aus PostgreSQL
    gelesen, sortiert nach `created_at DESC, id DESC`.

Der Worker erlaubt standardmäßig 16 gleichzeitige Ausführungen und höchstens
128 angenommene, noch laufende Tasks. Ein volles Pending-Limit führt zu HTTP
`503` und SOAP-Server-Fault. Schlägt die Datenbank nach SOAP-Annahme fehl, wird
ein Fehler-Event publiziert und das Frontend antwortet `502`.

The limits are configurable with `WORKER_MAX_CONCURRENCY` and
`WORKER_MAX_PENDING`. Result and error events use the Redis key
`calc:result:<calculation_id>`; each stream is capped at one entry and expires
after 60 seconds. On `SIGINT` or `SIGTERM`, the server shuts down gracefully
and waits for active worker tasks to finish.

## Schnittstellen

Die öffentlichen HTTP-Verträge, Reihenfolgen, Statuscodes und Fehlertexte sowie
der vollständige SOAP-/WSDL-Vertrag sind in
[SPECS.md](SPECS.md#3-http-verträge) und
[SPECS.md](SPECS.md#4-soap-11-vertrag) verbindlich beschrieben.

- REST: `POST /api/calculate`, `GET /api/history`, `GET /api/health`.
- Liveness: `GET /healthz` auf Frontend und Backend.
- Intern SOAP: `POST /ws/calculator`, `GET /ws/calculator.wsdl`.
- Browser-OTLP: POST-Routen `/otel/v1/traces`, `/otel/v1/metrics`,
  `/otel/v1/logs`.

SOAP nutzt Namespace `urn:verteilter-taschenrechner:soap:v1`. XML wird nur
mit parserseitiger Ablehnung von `DOCTYPE` und externen Entitäten verarbeitet.

## Datenmodell

Die Tabelle `calculations` enthält `id BIGSERIAL`, eindeutige UUID
`calculation_id`, beide Operanden als `NUMERIC(24, 10)`, Operator als
`VARCHAR(1)`, Ergebnis als `NUMERIC(36, 10)` und UTC-Zeitstempel
`TIMESTAMPTZ`. Constraints validieren Operator und Divisor. Der Index
`idx_calculations_created_at_desc` sortiert nach `created_at DESC, id DESC`.
Das vollständige Schema steht unter [SPECS.md](SPECS.md#postgresql-schema).

## Container und Betrieb

Der Compose-Stack hat drei Netze: `edge_net` enthält ausschließlich WebUI und
Frontend; `core_net` enthält Frontend, Backend, Datenbank, Redis, Collector und
`oteltui`; das interne `metrics_net` (`172.30.77.0/24`) enthält nur WebUI und
Collector für den `stub_status`-Scrape (`/nginx_status`, nur aus diesem Netz
erlaubt) und hat keinen Host-Port. Nur Nginx bindet einen
Loopback-Host-Port an den Host
(`WEBUI_PORT` aus `config/local-secrets.conf`, standardmäßig `8080`;
intern `8080`). Healthchecks,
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

Die WebUI bleibt unverändert statisch. Nginx reicht nur API- und festgelegte
OTLP-Pfade an das Frontend weiter; übrige `/otel/`-Pfade erhalten `404`.

## Observability

OpenTelemetry exportiert Traces, Metriken und Logs über den Collector zu
`oteltui`. Der Trace umfasst Browser, Nginx, Frontend, SOAP, Backend,
PostgreSQL und Stream-Consume. Service-Namen, Spans, Instrumente, Attribute und
Pipeline stehen in [observability.md](observability.md).

## Entscheidungen

- Redis Streams bilden den asynchronen Ergebnisweg.
- REST außen und SOAP 1.1 zwischen Frontend und Backend.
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
