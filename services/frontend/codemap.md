# services/frontend/

## Responsibility

REST-Frontend des verteilten Taschenrechners: axum-Dienst `calc-frontend`
(Lib `calc_frontend`), der Rechenaufträge per gRPC an das Backend gibt,
Ergebnisse aus dem Redis-Stream liest, den Verlauf aus PostgreSQL liefert,
Health-Prüfungen beantwortet und OTLP-Signale an den Collector weiterreicht.

## Design

- Ein Crate mit Bibliothek und Binär (`Cargo.toml`): `src/main.rs` ist der
  Einstieg, die Logik liegt in den Modulen unter `src/`.
- Ports-und-Adapter: Handler hängen an Traits (`BackendClient`,
  `ResultReader`, `HistoryReader`, `HealthChecker`, `OtelForwarder`);
  Redis, gRPC, PostgreSQL und OTel-Gateway sind austauschbare Adapter.
- Der gRPC-Client (`src/grpc_client.rs`) wird über `build.rs` aus
  `proto/calculator.proto` erzeugt; das Builder-Image trägt dafür
  `protobuf-compiler`.
- `AppState` hält jeden Port optional; ein ungebundener Port antwortet mit
  503 statt still weiterzulaufen. Es gibt keine stillen Fallbacks.
- Fehlerantworten sind JSON `{"detail":…}` mit den wörtlichen Meldungen aus
  `docs/SPECS.md` §3.
- Konfiguration (`config.rs`) bündelt Bind- und Endpunktfelder aus Umgebung
  oder Map, sonst gelten die Defaults aus §6.
- Der `Containerfile` baut mehrstufig: Builder kompiliert das Binär
  (`cargo build --release --locked -p calc-frontend`), das Laufzeit-Image
  (debian-slim) trägt nur Binär, CA-Zertifikate und curl für den
  Healthcheck; Prozess läuft als Non-Root `10001:10001`.

## Flow

- `main.rs` lädt die `Config`, startet das OTLP-TCP-Relay (Port 4317),
  baut die Adapter und den `ServiceHealth`-Prüfer und bindet den Router.
- `POST /api/calculate`: JSON prüfen, Operanden parsen, Division durch 0
  ablehnen, dann gRPC `SubmitCalculation` an das Backend (h2c, Port 50051,
  Bearer-Token, Timeouts Connect 1 s / Read 2 s) und `XREAD COUNT 1 BLOCK 5000`
  auf `calc:result:<id>`; die Antwort trägt das gelesene Ergebnis.
- Ergebnis-Lage: gRPC `INVALID_ARGUMENT` → 422, Transport-/Deadline- oder
  `UNAVAILABLE`/`RESOURCE_EXHAUSTED`-Fehler → 502 (SOAP-Präfix bleibt),
  Stream-Timeout → 504, nicht erreichbarer Stream → 502.
- `GET /api/history`: zehn neueste Zeilen aus PostgreSQL; SQLCommenter
  reicht den `traceparent` an die Datenbank weiter.
- `GET /api/health`: `db_ok`, `redis_ok`, `collector_ok` laufen parallel;
  `GET /healthz` ist reine Liveness (Compose-Healthcheck).
- `POST /otel/v1/{traces,metrics,logs}`: Content-Type und Größe (262144
  Byte) prüfen, dann an den Collector weiterreichen.
- Das TCP-Relay kopiert bidirektional zu Collector-gRPC und startet nach
  einem Fehler mit begrenztem Backoff neu.

## Integration

- Backend: gRPC (h2c) auf `backend:50051` über `calculator.v1.CalculatorService`
  aus `proto/calculator.proto`; Konfiguration `backend_grpc_url` (Compose:
  `BACKEND_GRPC_URL`). Der SOAP-Dienst auf Port 8001 bleibt im Backend
  bestehen, wird vom Frontend aber nicht mehr genutzt.
- Redis `mq`: Ergebnis-Stream `calc:result:<id>`.
- PostgreSQL `db`: Tabelle `calculations` für den Verlauf.
- OTel-Collector: OTLP-HTTP (4318) und OTLP-gRPC (4317).
- Gemeinsamer Kern `calc_core`: Decimal, SOAP, OTel, OTLP und Perzentile.
- Details der Module: [src/codemap.md](src/codemap.md).
