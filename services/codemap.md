# services/

## Responsibility

- Alle Dienste des verteilten Taschenrechners: Backend, Frontend, WebUI,
  Datenbank und OTel-Collector, jeweils als eigener Ordner mit
  Container-Build und Codemap.
- Die Ordner enthalten Code, Konfiguration oder beides; die Compose-Datei
  `podman-compose.yml` im Projektwurzelverzeichnis verdrahtet sie.

## Design

- Ein Dienst pro Ordner, ein Container pro Dienst; jede Codemap
  beschreibt nur ihren Ordner.
- Kein gemeinsames Runtime-Framework: Rust (backend, frontend),
  Nginx/JavaScript (webui), PostgreSQL (db), OTel-Collector (otel).
- Der geteilte Kern liegt nicht hier, sondern in `crates/calc-core`.
- Netze trennen die Zonen: `edge_net` (WebUI, Frontend),
  `core_net` (Frontend, Backend, DB, MQ, Collector, oteltui), sowie
  `metrics_net` intern (WebUI, Collector).

## Flow

Laufzeit-Topologie (wer spricht mit wem):

- Browser → webui:8080 (Host-Port) → Nginx.
- webui/nginx → frontend:8000 für `/api/` und `/otel/`.
- frontend → backend:50051 per gRPC (h2c, `calculator.v1.CalculatorService`,
  kein Host-Port); der SOAP-Dienst auf 8001 (`/ws/calculator`) bleibt im
  Backend bestehen, wird vom Frontend aber nicht mehr genutzt.
- frontend und backend → db:5432 (PostgreSQL).
- backend → mq:6379 (Redis, Ergebnis-Stream); frontend liest ihn.
- webui, frontend, backend, db → otel-collector (OTLP 4317/4318).
- collector → oteltui:4317; collector scraped db, mq und
  webui:8080/nginx_status.

`mq` (Redis) und `oteltui` sind Compose-Dienste, aber keine Ordner
unter `services/`.

## Integration

Unterordner mit eigener Codemap:

- [`backend/`](backend/codemap.md) — gRPC- und SOAP-Server, Worker, Adapter an
  PostgreSQL und Redis; Details in
  [`backend/src/`](backend/src/codemap.md) und
  [`backend/src/adapters/`](backend/src/adapters/codemap.md).
- [`frontend/`](frontend/codemap.md) — REST-Frontend, gRPC-Client,
  Redis-Reader, Verlauf, OTLP-Gateway; Details in
  [`frontend/src/`](frontend/src/codemap.md).
- [`webui/`](webui/codemap.md) — statische Oberfläche, Nginx als
  Reverse Proxy und Browser-Telemetrie.
- [`db/`](db/codemap.md) — PostgreSQL-Image mit pg_otel und Anfangsschema.
- [`otel/`](otel/codemap.md) — OTel-Collector-Konfiguration und
  Laufzeit-Overlay unter `runtime/`.
- Übergeordnet: `podman-compose.yml`, `config/` und `docs/` im
  Projektwurzelverzeichnis.
