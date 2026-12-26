# services/backend/

## Responsibility

- Backend-Dienst der verteilten Taschenrechner-Anwendung: gRPC- und
  SOAP-1.1-Server, asynchroner Berechnungs-Worker und Anbindung an PostgreSQL
  und Redis.
- Crate `calc-backend` mit der Bibliothek `calc_backend` und dem
  Binär `calc-backend`; gRPC (h2c) auf Port 50051
  (`calculator.v1.CalculatorService`, kein Host-Port) sowie Port 8001 für
  SOAP (`/ws/calculator`), WSDL (`/ws/calculator.wsdl`) und Health
  (`/healthz`).
- Die Fachlogik für XML, Dezimalarithmetik und Operatorauswertung
  liegt nicht hier, sondern im Kern `calc_core`.

## Design

- Hexagonaler Aufbau: `domain` und `ports` bilden den Kern,
  `worker` orchestriert, `adapters` liefern die Infrastruktur,
  `server` ist die HTTP-Schicht, `config` und `telemetry` sind
  Querschnittsmodule.
- `ports` deklariert die Traits `CalculationStore` und
  `ResultPublisher` samt Fehlertypen und der kanonischen
  Redis-Feldreihenfolge aus SPECS §5.
- `worker` begrenzt die Parallelität per `Semaphore` und die
  angenommenen Tasks per `AtomicUsize`/`WorkerPermit`.
- `server` trennt einen synchronen, testbaren Kern von den dünnen
  axum-Handlern.
- `grpc` implementiert den gRPC-Dienst aus `proto/calculator.proto`
  (tonic/prost, 64-KiB-Nachrichtenlimit, Bearer-Auth, Fehlerabbildung);
  `serve_grpc_with_shutdown` beendet ihn graceful, `serve_grpc` bleibt als
  Einstieg ohne Shutdown erhalten.
- `adapters` implementiert die Ports mit `PostgresStore`
  (deadpool-postgres) und `RedisPublisher`
  (MultiplexedConnection).
- Das Containerfile baut mehrstufig (Rust-Builder mit
  `protobuf-compiler` für `build.rs`, Debian-Laufzeit) und startet das
  Binär als Non-root-Benutzer `10001:10001`.

## Flow

Weg einer SOAP-Anfrage:

1. `main` baut `Config`, die Adapter, den `Worker` und `AppState` und
   startet axum mit `shutdown_signal`.
2. `soap_handler` liest das `traceparent`-Header und begrenzt den
   Body auf das erlaubte Maß.
3. `handle_soap` parst, validiert, reserviert einen Pending-Platz und
   antwortet mit `202`.
4. `Worker::process_one` rechnet, speichert zuerst und
   veröffentlicht danach das Ergebnis.
5. Fehlerpfade: HTTP 400 bei Parse- und Validierungsfehlern, HTTP 503
   bei Auslastung; Rechen-, Store- und Publisher-Fehler gehen über
   `publish_error` oder als `Err` an den Task.

## Integration

- `calc_core` (`crates/calc-core`): SOAP-Parsen und -Bauen, WSDL,
  `Decimal`, `Operator` und OTLP-Aufzeichnung.
- PostgreSQL (`db`) für die Tabelle `calculations`; Redis (`mq`) für
  die Streams `calc:result:<calculation_id>`, gelesen vom Frontend.
- Verdrahtet in `podman-compose.yml` (gRPC 50051 ohne Host-Port, Port
  8001, Healthcheck auf `/healthz`); gestartet über
  `services/backend/Containerfile`.
- Weitere Dienste: `services/frontend`, `services/webui`,
  `services/db`, `services/otel`.
- Unterseiten: [src/codemap.md](src/codemap.md) und
  [src/adapters/codemap.md](src/adapters/codemap.md).
