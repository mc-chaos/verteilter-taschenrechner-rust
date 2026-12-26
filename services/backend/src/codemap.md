# services/backend/src/

## Responsibility

- Quellcode der Backend-Bibliothek `calc_backend` und des Binärs
  `calc-backend`: gRPC- und SOAP-1.1-Server, asynchroner Berechnungs-Worker
  und Anbindung an PostgreSQL und Redis.
- Nimmt gRPC-Aufträge auf Port 50051 (`calculator.v1.CalculatorService` aus
  `proto/calculator.proto`, h2c) und SOAP-Aufträge an
  (`POST /ws/calculator`), liefert WSDL (`GET /ws/calculator.wsdl`) und
  Health (`GET /healthz`) auf Port 8001.
- Validiert und rechnet Aufträge, persistiert das Ergebnis und
  veröffentlicht es als Redis-Stream (SPECS §4 und §5).
- Enthält keine eigene Fachlogik für XML, Dezimalarithmetik oder
  Operatorauswertung; diese kommt aus dem Kern `calc_core`.
- Unterordner: `adapters/` mit den echten Infrastruktur-Adaptern.

## Design

- Hexagonaler Aufbau: `domain` und `ports` bilden den Kern, `worker`
  orchestriert, `adapters` liefern die Infrastruktur, `server` ist die
  HTTP-Schicht, `config` und `telemetry` sind Querschnittsmodule.
- `ports`: Traits `CalculationStore` (`insert`, `insert_with_trace`) und
  `ResultPublisher` (`publish_result`, `publish_error`) samt
  `StoredCalculation`, `PublishedResult`, `StoreError` und `PublishError`.
  `result_stream_fields` und `error_stream_fields` fixieren die exakte
  Redis-Feldreihenfolge aus SPECS §5.
- `grpc`: `pb` (aus `build.rs`), `GrpcState { worker, validator }`,
  `serve_grpc` und `serve_grpc_with_shutdown`; prüft Bearer-Token
  (`typ=at+jwt`, `aud=backend`), begrenzt Nachrichten auf 64 KiB, validiert
  die UUID und bildet Fehler auf gRPC-Status ab (SPECS §4).
- `domain`: `ValidatedCalculation::from_request` prüft die UUID,
  Operanden und Operator über `calc_core` und lehnt Division durch Null ab;
  `compute` rechnet und quantisiert auf zehn Nachkommastellen.
- `worker`: `Worker` hält `Arc<dyn CalculationStore>` und
  `Arc<dyn ResultPublisher>`. Ein `Semaphore` begrenzt parallele Tasks
  (`max_concurrency`, Standard 16), ein `AtomicUsize` mit `WorkerPermit`
  die angenommenen Tasks (`max_pending`, Standard 128).
- `server`: synchroner, testbarer Kern (`handle_soap`, `handle_wsdl`,
  `handle_healthz`) plus dünne axum-Handler und `router`; `AppState`
  bündelt Worker und SOAP-Endpunkt.
- `config`: `Config::from_map` und `from_env`; über die Umgebung kommen
  nur `WORKER_MAX_CONCURRENCY` und `WORKER_MAX_PENDING`, alle anderen
  Felder (Datenbank-, Redis-URL, SOAP-Endpunkt, Bind-Adresse) haben
  Defaults aus SPECS §5.
- `adapters`: `PostgresStore` (deadpool-postgres-Pool) implementiert
  `CalculationStore`; `RedisPublisher` (MultiplexedConnection)
  implementiert `ResultPublisher`. Details in `adapters/codemap.md`.
- `telemetry`: prozesslokale Metriken `calculator.backend.calculations`
  und `calculator.backend.compute.duration`, Span `calculator.compute`
  und ein begrenzter Span-Puffer, gespiegelt an den OTLP-Export.

## Flow

Weg einer SOAP-Anfrage:

1. `main` baut `Config`, OTLP-Export, `PostgresStore`, `RedisPublisher`,
   `Worker` und `AppState`, bindet den Listener und startet axum mit
   `shutdown_signal` (`SIGINT`/`SIGTERM`).
2. `soap_handler` liest das optionale `traceparent`-Header und höchstens
   ein Byte über `SOAP_REQUEST_LIMIT_BYTES` vom Body.
3. `handle_soap` parst mit `calc_core::soap::parse_submit_request`,
   validiert mit `ValidatedCalculation::from_request`, reserviert per
   `Worker::try_reserve` einen Pending-Platz und antwortet mit `202` und
   `build_submit_response`.
4. `tokio::spawn` startet `Worker::process_one`; das Permit lebt im Task
   und wird erst bei dessen Ende freigegeben.
5. `process_one` erwirbt ein Semaphore-Permit, öffnet einen
   `ComputeSpan`, rechnet über `calc_core` und ruft bei Erfolg
   `store.insert_with_trace` auf.
6. Nach dem Commit baut der Worker `PublishedResult` aus den kanonischen
   Operanden, dem Ergebnis und dem Zeitstempel des Stores und ruft
   `publisher.publish_result` auf.

Fehlerpfade:

- Parse- oder Validierungsfehler: HTTP 400 mit Client-Fault.
- Ausgelasteter oder nicht initialisierter Dienst: HTTP 503 mit
  Server-Fault.
- Rechen- oder Store-Fehler: `publish_error` (feste Detailzeile, ohne
  rohen Fehlertext) und `Err` an den Task.
- Publisher-Fehler: nur `Err`, kein bestätigter Ergebnisweg (SPECS §5).

## Integration

- `calc_core` (`crates/calc-core`): SOAP-Parsen und -Bauen, WSDL,
  `Decimal`, `Operator`, `CalcError`, `TraceParent`, SQLCommenter,
  OTLP-Aufzeichnung und Perzentilschätzung.
- PostgreSQL: Tabelle `calculations` über den Dienst `db`; Redis: Streams
  `calc:result:<calculation_id>` auf `mq`, gelesen vom Frontend.
- `main` wird vom Container `services/backend/Containerfile` gestartet,
  verdrahtet in `podman-compose.yml` (gRPC 50051 ohne Host-Port, Port 8001,
  Healthcheck auf `/healthz`).
- Weitere Dienste: `services/frontend`, `services/webui`,
  `services/db`, `services/otel`.
