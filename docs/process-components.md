# Prozess- und Komponentenbeschreibung

[README.md](../README.md) → [docs/index.md](index.md) →
**process-components.md**

Prozesse und Komponenten des Ist-Zustands aus
`podman-compose.yml` und `services/`. Diagramme:
[architecture-diagrams.md](architecture-diagrams.md).

## Prozesse

| Prozess | Start/Abhängigkeit | Läuft als |
|---|---|---|
| `webui` (Nginx) | nach gesundem `frontend` | UID `101` |
| `frontend` (Rust) | DB, Redis, Backend gesund | UID `10001` |
| `backend` (Rust) | DB, Redis gesund; Collector gestartet | UID `10001` |
| `db` (PostgreSQL) | Named Volume `calc_pgdata` | Image-Entrypoint |
| `mq` (Redis) | `--requirepass`, ohne Persistenz | Image-Entrypoint |
| `otel-collector` | DB, Redis gesund; `oteltui` gestartet | UID `10001` |
| `oteltui` | interaktives TTY im Netz `core_net` | non-root |
| Browser | lädt WebUI, sendet REST und OTLP | — |
| Host-Skripte | `stack-up.sh`, `run-e2e.sh`, `cargo.sh` | lokaler Nutzer |

Startreihenfolge läuft über Compose-`depends_on` mit
`service_healthy`; Healthchecks laufen alle 10 s
(Frontend/Backend per `curl /healthz`, DB per `pg_isready`,
Redis per authentifiziertem `PING`).

## Komponenten

Das Frontend verwendet für Berechnungsaufträge den Backend-gRPC-Dienst. Der
SOAP-Server des Backends mit WSDL bleibt zusätzlich bestehen, ist aber kein
Frontend-Clientpfad mehr.

| Komponente | Pfad | Verantwortung |
|---|---|---|
| `calc-core` | `crates/calc-core` | Dezimal, Validierung |
| Backend | `services/backend` | SOAP- und gRPC-Service, Worker, DB, Stream |
| Frontend | `services/frontend` | REST, gRPC-Client, Verlauf, OTLP |
| WebUI | `services/webui` | Statische Seite, Nginx-Proxy |
| DB-Init | `services/db/01-init.sh` | Schema, `pg_otel`, Monitor-Rolle |
| Collector | `services/otel` | OTLP-Empfang, Filter, Export |
| Redis-Stream | `mq` (`calc:result:<id>`) | Ergebnis- und Fehler-Events |
| `oteltui` | Image `otel-tui:v0.7.6` | Terminal-Ansicht der Signale |

Im aktuellen Quellstand liegen im Frontend API (`api.rs`), gRPC-Client
(`grpc_client.rs`), Redis-Reader (`redis_reader.rs`),
DB-Reader (`db_reader.rs`) und OTLP-Gateway (`otel.rs`,
`telemetry.rs`) getrennt. Im Backend liegen SOAP-Server (`server.rs`),
gRPC-Service (`grpc.rs`), Worker (`worker.rs`), PostgreSQL-Store und
Redis-Publisher (`src/adapters/`) getrennt.

## Lebenszyklus und Betrieb

- **Start:** `scripts/stack-up.sh` lädt die lokalen Secrets,
  prüft die Monitoring-Rolle und wartet auf `/api/health`.
  Fehlt die Konfiguration, erzeugt `--init-local-secrets`
  zufällige Werte (`chmod 600`).
- **DB-Init:** `01-init.sh` läuft nur auf leerem Volume.
  Fehlen Extension oder Rolle auf Bestands-Volume, bricht
  der Start fail-fast ab; Abhilfe ist
  `scripts/stack-down.sh --volumes`.
- **Stopp:** `scripts/stack-down.sh` fährt den Stack ab;
  `--volumes` löscht zusätzlich `calc_pgdata`.
- **Shutdown:** Backend wartet bei `SIGINT`/`SIGTERM` auf
  das kontrollierte Herunterfahren des gRPC-Servers ab, lässt laufende
  Requests abschließen und wartet danach auf laufende Worker-Tasks. Das
  Frontend-OTLP-Relay startet nach einem Fehler mit begrenztem Backoff
  (250 ms bis 30 s) neu und meldet jeden Fehlschlag mit Versuchszahl
  ([observability.md](observability.md)).
- **Testbetrieb:** `scripts/run-e2e.sh` baut auf, prüft über
  die WebUI und baut danach wieder ab (`--keep-up` hält den
  Stack für Fehlersuche). Cargo läuft nur per
  `scripts/cargo.sh` im gepinnten Container.
