# services/frontend/src/

## Responsibility

REST-Frontend des verteilten Taschenrechners als Bibliothek `calc_frontend`
und Binär `calc-frontend`: axum-Router, gRPC-Client, Redis-XREAD-Reader,
PostgreSQL-Verlauf, Health-Prüfung und OTLP-Gateway.

## Design

- `lib.rs` exportiert die Module und `truncate_utf8` (UTF-8-sichere Kürzung).
- `ports.rs` definiert die Ports (`BackendClient`, `ResultReader`,
  `HistoryReader`, `HealthChecker`, `OtelForwarder`) und die Datenverträge
  (`StreamResult`, `StreamOutcome`, `HistoryEntry`, `Signal`, `BackendError`).
- `grpc_client.rs` enthält `GrpcBackendClient` (tonic/prost aus
  `proto/calculator.proto`, h2c, Bearer-Metadata, `traceparent`, Timeouts
  Connect 1 s / Read 2 s); `build.rs` erzeugt den Proto-Code.
- Adapter sind austauschbar: Die Handler hängen nur an den Traits.
- `AppState` (`api.rs`) hält jeden Port optional; ein ungebundener Port
  antwortet mit 503, statt still weiterzulaufen.
- Fehlerantworten sind JSON `{"detail":…}` mit wörtlichen Meldungen aus
  `docs/SPECS.md` §3.
- `telemetry.rs` hält Zähler, Histogramme und Span-Puffer in einem globalen
  `Mutex` (`LazyLock`) und exportiert sie über `calc_core::otlp`.
- `config.rs` bündelt sieben Endpunkt- und Bind-Felder; sie kommen aus der
  Umgebung oder einer Map, sonst greifen die Defaults aus §6.

## Flow

- `main.rs` lädt die `Config`, startet das OTLP-TCP-Relay (Port 4317), baut
  die Adapter und den `ServiceHealth`-Prüfer und bindet dann den Router.
- `POST /api/calculate`: JSON prüfen, Operanden parsen, Division durch 0
  ablehnen, dann `GrpcBackendClient::submit` per gRPC an das Backend und
  `RedisStreamReader::read_result` (`XREAD COUNT 1 BLOCK 5000` auf
  `calc:result:<id>`); die Antwort trägt das gelesene Ergebnis als JSON.
- Ergebnis-Lage: gRPC `INVALID_ARGUMENT` → 422, Transport-/Deadline- oder
  `UNAVAILABLE`/`RESOURCE_EXHAUSTED`-Fehler → 502 (SOAP-Präfix bleibt),
  Stream-Timeout → 504, nicht erreichbarer Stream → 502.
- `GET /api/history`: `PostgresHistoryReader` liest die zehn neuesten
  Zeilen; SQLCommenter reicht den `traceparent` an die Datenbank weiter.
- `GET /api/health`: `db_ok`, `redis_ok`, `collector_ok` laufen parallel und
  liefern Status samt OTel-Zählern; `GET /healthz` ist reine Liveness.
- `POST /otel/v1/{traces,metrics,logs}`: Content-Type und Größe (262144
  Byte) prüfen, dann `OtelGateway::forward` an den Collector.
- Das TCP-Relay kopiert bidirektional zu Collector-gRPC und startet nach
  einem Fehler mit begrenztem Backoff neu.

## Integration

- Backend: gRPC (h2c) auf `backend:50051` über `calculator.v1.CalculatorService`
  aus `proto/calculator.proto` (`backend_grpc_url`).
- Redis `mq`: Ergebnis-Stream `calc:result:<id>`.
- PostgreSQL `db`: Tabelle `calculations` für den Verlauf.
- OTel-Collector: OTLP-HTTP (4318) und OTLP-gRPC (4317).
- Gemeinsamer Kern `calc_core`: Decimal, SOAP, OTel, OTLP und Perzentile.
