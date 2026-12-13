# services/otel/

## Responsibility

Betreibt den OpenTelemetry Collector Contrib (0.114.0) des verteilten
Taschenrechners. Er ist die zentrale Drehscheibe für Telemetrie: er
empfängt OTLP-Signale von Frontend, Backend und WebUI, erfasst
Servermetriken von PostgreSQL, Redis und Nginx, leitet aus den Spans
Dauer-Histogramme ab und exportiert alles an `oteltui`. Dieser Ordner
enthält ausschließlich Konfiguration, keinen Code.

## Design

- **Zwei getrennt gepflegte Konfigurationsteile.** Die Hauptkonfiguration
  `otel-collector-config.yaml` trägt Receiver, Processor, Connector,
  Exporter und Pipelines. Das Laufzeit-Overlay
  `runtime/otel-collector-overlay.yaml` wird zusätzlich geladen
  (`--config Haupt --config Overlay`) und überschreibt nur bewusst offen
  gelassene Endpunkte (Healthcheck, Prometheus-Metriken, PostgreSQL- und
  Redis-Passwort).
- **Secrets nie im Repository.** Beide Dateien referenzieren
  Zugangsdaten nur über `${env:...}`-Platzhalter; die Werte kommen zur
  Laufzeit aus `config/local-secrets.conf` (env_file). Das Overlay
  enthält selbst keine Geheimnisse.
- **Kardinalitätsarme Metriken.** Der spanmetrics-Connector verwirft die
  Dimension `span.name`, weil SQL-Spans den Statement-Text als Namen
  tragen können. HTTP-Spans werden über `http.request.method` und
  `http.route` unterschieden.
- **Explizite Histogramm-Buckets** sind die Grundlage für Perzentile:
  Der Collector erzeugt keine Quantil-Datenpunkte, p50/p90/p95/p99
  werden aus kumulierten Bucket-Zählern interpoliert (wie
  `histogram_quantile` in Prometheus).
- **Live-Neuladen statt Neustart.** `scripts/reload-otel-collector.sh`
  validiert beide Dateien zuerst im laufenden Container
  (`/otelcol-contrib validate`) und sendet erst danach SIGHUP. Eine
  fehlerhafte Bearbeitung kann den Collector so nicht abstürzen.

## Flow

Signalwege in den Collector hinein:

- **OTLP-Receiver** nimmt gRPC auf `0.0.0.0:4317` und HTTP auf
  `0.0.0.0:4318` entgegen. Frontend und Backend exportieren direkt über
  `otel-collector:4318`; das Nginx-OTel-Modul der WebUI sendet Spans an
  `frontend:4317`, und der Frontend-Relay (Port 4317) reicht sie an den
  Collector-gRPC weiter.
- **Nginx-Receiver** scrapt `http://webui:8080/nginx_status` (stub_status,
  alle 30s) für Verbindungs- und Request-Zähler. Die Request-Rate,
  Fehlerrate und Latenz-Perzentile der Nginx-Spans liefert zusätzlich
  spanmetrics (Dimension `service.name=calculator-webui-nginx`).
- **PostgreSQL-Receiver** liest `db:5432` als `OTEL_MONITOR_USER` (30s,
  TLS insecure), **Redis-Receiver** `mq:6379` mit `REDIS_PASSWORD`.

Pipelines (`service.pipelines`):

- **traces:** `otlp` → `memory_limiter` → `filter/drop_healthz` → `batch`
  → Exporter `otlp/oteltui` und Connector `spanmetrics`.
- **metrics:** Receiver `otlp`, `postgresql`, `redis`, `nginx` und
  `spanmetrics` → `memory_limiter` → `batch` → `otlp/oteltui`.
- **logs:** `otlp` → `memory_limiter` → `batch` → `otlp/oteltui`.

Der `filter/drop_healthz`-Processor entfernt Healthcheck- und
Probe-Spans (Pfad `/healthz`, `otel_monitor`-Abfragen, `SELECT 1`) nur
aus der Trace-Pipeline; Metriken und Logs durchlaufen ihn nicht.
`memory_limiter` (128 MiB, 32 MiB Spike) und `batch` (5s, 512) schützen
den Collector in allen Pipelines.

Der spanmetrics-Connector liest die gefilterten Spans und erzeugt
`traces.span.metrics.calls` (Counter) und
`traces.span.metrics.duration` (Histogramm in ms, Flush alle 15s,
Buckets 1..10000).

## Integration

- **Sendende Dienste:** backend und frontend via `crates/calc-core`
  (`otlp.rs`/`otel.rs`, `ExportConfig::from_env`) über OTLP/HTTP; webui
  über das Nginx-OTel-Modul (`calculator-webui-nginx`) und
  `otel-browser.js`, das `/otel/v1/{traces,metrics,logs}` an das Frontend
  weiterreicht.
- **Nginx** erlaubt `/nginx_status` genau dem internen Metrik-Subnetz
  `172.30.77.0/24` (`services/webui/nginx.conf`), das WebUI und Collector
  teilen (`metrics_net` in `podman-compose.yml`).
- **Ausgehend:** Exporter `otlp/oteltui` → `oteltui:4317` (gRPC, TLS
  insecure) für alle drei Signalarten. Ein optionaler Debug-Exporter
  `otlphttp/otel_mcp` (`host.containers.internal:4318`) ist standardmäßig
  auskommentiert und wird mit `scripts/toggle-otel-debug.sh` umgeschaltet.
- **Betrieb:** Healthcheck-Extension auf `0.0.0.0:13133`, Collector-
  Eigenmetriken (Prometheus) auf `0.0.0.0:8888`; beides wird im Overlay
  erneut gesetzt.
