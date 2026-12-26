# Observability

[README.md](../README.md) → [docs/index.md](index.md) → **observability.md**

## Ziel und Exportweg

Eine Berechnungsinteraktion soll als zusammenhängender Trace von Browser über
Nginx, Frontend, gRPC-Aufruf und Backend bis PostgreSQL und Redis-Verarbeitung
in `oteltui` sichtbar sein. Traces, Metriken und Logs verwenden OpenTelemetry
und OTLP. PostgreSQL liefert zusätzlich SQL-Traces und Logs über `pg_otel`;
PostgreSQL- und Redis-Servermetriken werden vom Collector erfasst.

Das Frontend verwendet den gRPC-Client für Berechnungsaufträge und setzt einen
vorhandenen W3C-`traceparent` als gRPC-Metadatum. Der Backend-gRPC-Handler liest
dieses Metadatum derzeit nicht aus und reicht deshalb keinen eingehenden
Trace-Kontext an den Worker oder Redis-Stream weiter. Ein durchgängiger Trace
über diesen gRPC-Aufruf ist damit im aktuellen Quellstand nicht hergestellt.

Collector-Endpunkte im internen `core_net`:

| Zweck | Endpoint |
|---|---|
| OTLP/gRPC | `otel-collector:4317` |
| OTLP/HTTP | `otel-collector:4318` |
| Healthcheck | `otel-collector:13133` |
| Prometheus-Metriken | `otel-collector:8888/metrics` |
| Exportziel | `oteltui:4317` |

Der Host erhält keinen Collector-Port. Die WebUI bietet nur die festgelegten
OTLP-Ingest-Pfade an; alle anderen Pfade unter `/otel/` liefern `404`.
Frontend und Nginx erzeugen auf Ingest- und Weiterleitungspfaden keine
zusätzlichen Spans.

## Services und Spans

| Service | Spans und wesentliche Attribute |
|---|---|
| `calculator-webui-browser` | `ui.calculate`, `calculator.calculate`, `records.load`; HTTP-Requests mit `http.request.method`, `url.path`, `http.response.status_code` |
| `calculator-webui-nginx` | Nginx-HTTP-Spans; Trace-Kontext wird zwischen Browser und Frontend propagiert |
| `calculator-frontend` | REST-Server-Spans; `frontend.result.consume` mit `calculation.id`, `calculation.result` und gegebenenfalls Span-Link zum gespeicherten Trace-Kontext |
| `calculator-backend` | In-process-Berechnungs- und DB-Spans; `calculator.compute` mit `calculation.id`, `calculation.operator` |
| `calculator-postgresql` | SQL-Traces und Logs über `pg_otel`, korreliert per SQLCommenter-`traceparent` |

Browser sendet die drei Spans einer Berechnungsinteraktion gemeinsam in einem
OTLP-Trace-POST. Die `POST /api/calculate`- und folgende
`GET /api/history`-Requests teilen sich eine Trace-ID. Der Client überträgt
den Trace-Kontext zusätzlich im gRPC-Metadatum `traceparent`; der Backend-
Handler ignoriert dieses Metadatum derzeit. Daher teilen Backend-Berechnung,
Stream-Eintrag und Consume-Span auf diesem Pfad den Frontend-Trace-Kontext
nicht.

Die Rust-Dienste besitzen keine ASGI-Schicht; ihre Anwendungs-Spans
entstehen in-process (siehe Abschnitt „Rust-Anwendungstelemetrie").
`/healthz` und `/otel/**` sind nicht als eingehende Anwendungs-Spans
instrumentiert. PostgreSQL-Probe-Spans (unter anderem
`SELECT 1`, Monitoring-User-Abfragen und Root-SELECTs) werden in der
Trace-Pipeline gefiltert.

## Metriken

| Name | Typ | Einheit | Attribute |
|---|---|---|---|
| `calculator.backend.calculations` | Counter | `1` | `operator`, `status` |
| `calculator.backend.compute.duration` | Histogram | `ms` | `operator` |
| `calculator.backend.compute.duration.p50` | Gauge | `ms` | `operator` |
| `calculator.backend.compute.duration.p95` | Gauge | `ms` | `operator` |
| `calculator.backend.compute.duration.p99` | Gauge | `ms` | `operator` |
| `calculator.frontend.requests` | Counter | `1` | `operator`, `outcome` |
| `calculator.frontend.mq_wait.duration` | Histogram | `ms` | `operator` |
| `calculator.frontend.mq_wait.duration.p50` | Gauge | `ms` | `operator` |
| `calculator.frontend.mq_wait.duration.p95` | Gauge | `ms` | `operator` |
| `calculator.frontend.mq_wait.duration.p99` | Gauge | `ms` | `operator` |
| `webui.interaction.duration_ms` | Gauge | `ms` | `interaction.name` |
| `webui.leaf.expiry_seconds` | Gauge | `s` | – |
| `webui.leaf.renewal_overdue` | Gauge | `1` | – |
| `webui.leaf.renewal_daemon_up` | Gauge | `1` | – |

Die `.p50`/`.p95`/`.p99`-Gauges werden nicht gemessen, sondern aus
den Buckets der beiden Dauer-Histogramme geschätzt
(`crates/calc-core/src/percentile.rs`): lineare Interpolation
innerhalb des getroffenen Buckets. Ein exaktes Perzentil ist aus
Bucket-Zählungen nicht rekonstruierbar. Ohne beobachtete Werte
(leere Verteilung) gibt es keinen Datenpunkt; der Exporter lässt
die Gauge dann aus (`percentile(...) -> Option`, `None` = kein
Wert). Erzeugt werden die Gauges je Operator in
`services/backend/src/telemetry.rs` (`COMPUTE_DURATION_PERCENTILES`)
beziehungsweise `services/frontend/src/telemetry.rs`
(`MQ_WAIT_DURATION_PERCENTILES`).

Backend-Statuswerte sind `ok`, `error` und `rejected`; Frontend-Outcomes
umfassen `ok`, `error`, `rejected` und `timeout`. Collector-Metriken zählen
angenommene Spans, fehlgeschlagene Exporte, angenommene Metrikpunkte und
LogRecords. Die vollständigen Namen, Typen, Einheiten und Attribute aller
PostgreSQL- und Redis-Metriken sind nicht festgelegt.

## Leaf- und Renewal-Metriken (WebUI)

Der nginx-Leaf der WebUI wird im `webui`-Container überwacht. Der
command-Wrapper in `podman-compose.yml` startet
`scripts/leaf-renewal-metrics.sh` im Hintergrund und danach nginx im
Vordergrund; fällt der Loop aus, läuft nginx weiter, der Fehler steht im
Container-Log und die Metrik fehlt. Das Skript liest das Leaf-Zertifikat
(Standard `/etc/nginx/tls/tls.crt`), ermittelt Restlaufzeit und
Gesamtlaufzeit über `step certificate inspect` und sendet alle 60 s
(`INTERVAL`) StatsD-Gauges per UDP an `otel-collector:8125`.

| Name | Bedeutung |
|---|---|
| `webui.leaf.expiry_seconds` | Restlaufzeit des Leafs in Sekunden, nie negativ (ein abgelaufenes Zertifikat meldet `0`). |
| `webui.leaf.renewal_overdue` | `1`, wenn weniger als ein Sechstel der Laufzeit übrig ist, sonst `0`. |
| `webui.leaf.renewal_daemon_up` | `1`, solange ein `step ca renew`-Prozess läuft, sonst `0`. |

`step ca renew` erneuert bei zwei Dritteln verbrauchter Laufzeit. Der
Puffer bis zu einem Sechstel Restlaufzeit ist die Alarmgrenze: Ein Wert
`renewal_overdue = 1` heißt, das Renewal ist überfällig. Ein Alarm setzt
also auf `renewal_overdue` (überfällig) und `renewal_daemon_up = 0`
(Daemon tot, erneuert nie wieder) auf; `expiry_seconds` fällt dabei gegen
`0` und taugt als zweite, absolute Grenze.

Der Collector nimmt die Gauges über den `statsd`-Receiver
(UDP-Port `8125`, `aggregation_interval: 60s`) an; sie laufen in der
Metrik-Pipeline und werden wie die übrigen Metriken an `oteltui`
exportiert. StatsD kennt keine Authentifizierung; der UDP-Port liegt nur
im internen `metrics_net`, dessen einzige Teilnehmer WebUI und Collector
sind.

Ist das Zertifikat nicht lesbar oder nicht parsebar, schreibt das Skript
eine deutsche Warnung auf `stderr` und sendet in dieser Runde keine
Ablaufmetrik (kein stiller Fallback). Die Verfügbarkeit der WebUI hängt
nicht am Loop.

## Rust-Anwendungstelemetrie (Ist-Zustand)

Die Anwendungsmetriken und -spans der Rust-Dienste werden in
`services/backend/src/telemetry.rs` beziehungsweise
`services/frontend/src/telemetry.rs` im Prozess erfasst und über
`snapshot()` als `TelemetrySnapshot` bereitgestellt:

- Backend: Zähler `calculator.backend.calculations`, Histogramm
  `calculator.backend.compute.duration`, Span `calculator.compute`.
- Frontend: Zähler `calculator.frontend.requests`, Histogramm
  `calculator.frontend.mq_wait.duration`, Span `frontend.result.consume`
  mit Span-Link.

Die Rust-Telemetrie wird zusätzlich per OTLP/gRPC an den Collector
exportiert: `crates/calc-core/src/otlp.rs` (`calc_core::otlp::init`)
baut je Dienst Exporter für Traces, Metriken und Logs auf. Beide Dienste
starten den Export beim Prozessstart (`services/backend/src/main.rs`,
`services/frontend/src/main.rs`), und `telemetry.rs` leitet Zähler,
Histogramme, Spans und Logs an `calc_core::otlp` weiter; die
In-Process-Aufzeichnung per `snapshot()` bleibt daneben bestehen.
Endpunkt und Dienstname kommen aus `OTEL_EXPORTER_OTLP_ENDPOINT`
(Standard `http://otel-collector:4317`, OTLP/gRPC) beziehungsweise
`OTEL_SERVICE_NAME`; Compose setzt für beide Dienste denselben
Collector-Endpunkt. Metriken werden periodisch exportiert (Intervall
`METRIC_EXPORT_INTERVAL`, 10 s). Scheitert der Aufbau des Exports, ist
das auf `stderr` sichtbar und der Dienst läuft mit der
In-Process-Telemetrie weiter; fehlgeschlagene Exporte werden je Signal
und Anzahl gemeldet, ohne den Dienst zu beenden. Beim Herunterfahren
flusht `OtlpExport::shutdown` alle Signale. Die erfassten Signale
gelangen so über den Collector nach `oteltui`. Daneben bestehen die
übrigen OTLP-Wege für die PostgreSQL-Signale über `pg_otel` und das
Frontend-Log-/Trace-Relay beziehungsweise -Gateway für weitergeleitete
Signale.

Die Span-Puffer beider Dienste sind mit `SPAN_BUFFER_CAPACITY = 1024`
begrenzt. Bei voller Kapazität wird der älteste Span verworfen; verworfene
Spans werden in `dropped_spans` des Snapshots gezählt.

## Logs

OTel-LogRecords enthalten Zeitstempel, Severity-Text und -Nummer, Body und
Ressourcenattribut `service.name`. Anwendungslogs tragen außerdem
`logger.name`, `code.function` und `code.lineno`. Bei aktivem Trace-Kontext
werden Trace-ID und Span-ID übernommen. Browser-Logs nutzen Service-Name,
Zeitstempel, Severity und Body, ergänzt um Trace-/Span-ID, falls verfügbar.
PostgreSQL-Logs werden durch `pg_otel` exportiert.

Log-Inhalte bleiben auf notwendige Diagnoseinformationen wie Ereignis,
Operator und `calculation_id` begrenzt. Secrets und unnötige personenbezogene
Daten sind ausgeschlossen.

## Collector-Pipeline

- Receiver: OTLP/gRPC, OTLP/HTTP, PostgreSQL, Redis und Nginx
  (`stub_status` über `metrics_net`, Endpunkt
  `http://webui:8080/nginx_status`); in der Metrik-Pipeline
  zusätzlich `spanmetrics` aus den Traces und `statsd` für die
  Leaf-Metriken der WebUI.
- Prozessoren in den Signalpipelines: `memory_limiter` und `batch`.
- Nur Traces durchlaufen zusätzlich `filter/drop_healthz`.
- `memory_limiter`: Prüfintervall 1 s, Speicherlimit 128 MiB,
  Spike-Limit 32 MiB.
- `batch`: Timeout 5 s, Batchgröße 512.
- PostgreSQL-/Redis-/Nginx-Metriken werden alle 30 s gesammelt
  (Nginx: Verbindungs- und Request-Zähler aus `stub_status`).
- OTLP-Exporter sendet Traces, Metriken und Logs an `oteltui:4317` mit
  `tls.insecure: true` innerhalb des internen Netzes.
- PostgreSQL-Monitoring verwendet die Rolle mit `pg_monitor`; Redis-Passwort
  wird aus der Prozessumgebung bezogen.
- Der PostgreSQL-Receiver verbindet sich mit `tls.insecure: true` innerhalb
  des isolierten `core_net`.
- Das Laufzeit-Overlay `services/otel/runtime/otel-collector-overlay.yaml`
  setzt die Laufzeit-Passwörter für den PostgreSQL- und den Redis-Receiver
  und wiederholt identische `health_check`- und `telemetry.metrics`-Einträge
  der Hauptkonfiguration.
- Das 256-KiB-Payload-Limit (262144 Byte) setzen Nginx und Frontend durch;
  der OTLP-HTTP-Receiver des Collectors hat kein eigenes Body-Limit (offener
  Punkt: optional ergänzen).
- Optionaler `otlphttp/otel_mcp`-Debug-Exporter für Traces ist standardmäßig
  deaktiviert, zeigt auf `http://host.containers.internal:4318`
  (podman-spezifisch) und ist nicht Teil der Pipeline. Die Konfiguration
  setzt nur `compression: none`, kein `encoding: json`; ohne
  Encoding-Angabe gilt der Protobuf-Standard. Fehlgeschlagene Exporte werden
  nicht wiederholt (`retry_on_failure: enabled: false`).

Die Laufzeitprüfung in `scripts/stack-up.sh` kontrolliert Existenz
und TCP-Login der Monitoring-Rolle und zusätzlich ihre
`pg_monitor`-Mitgliedschaft: Die Query zählt `pg_otel`-Extension,
Rolle und Mitgliedschaft und erwartet `1|1|1`
(`scripts/stack-up.sh:244`); sonst bricht der Start mit Hinweis
auf `scripts/stack-down.sh --volumes` ab. Die Berechtigung selbst
wird im Init-Hook beim ersten Start auf leerem Volume vergeben
(siehe [architecture.md](architecture.md#container-und-betrieb)).

Der Filter verwirft Healthcheck-Spans nach URL-Attribut (`url.path`,
`http.target`, `http.route`) oder Span-Namen, PostgreSQL-Probe-Spans,
`otel_monitor`-Abfragen sowie SQL `SELECT 1`. Metriken und Logs durchlaufen
diesen Trace-Filter nicht.

## Gateway und Readiness

`POST /otel/v1/traces`, `/otel/v1/metrics` und `/otel/v1/logs` akzeptieren
`application/json` oder `application/x-protobuf` und maximal 256 KiB. Der
Collector erhält den ursprünglichen Body und Content-Type. Nginx setzt je
Signalpfad POST-only, 256-KiB-Limit sowie `30r/s` und Burst 60 mit `nodelay`.
Das Gateway liest Health- und Prometheus-Status parallel. Payloads über
262144 Byte beantwortet das Frontend mit `413` und der wörtlichen Meldung
`OTLP-Payload überschreitet das Limit von 262144 Bytes.`

Seit M11 verlangen die OTLP-Receiver (gRPC und HTTP) des
Collectors eine OIDC-Authentifizierung gegen Rauthy
(`oidc`-Authentifikator, Audience aus der Umgebung).
Signale ohne gültiges Token werden verworfen (`401` am
Receiver); die Berechnung läuft weiter. Ob alle internen
Produzenten (etwa `pg_otel`) Token senden können, ist offen
und wird hier nicht behauptet.

Zusätzlich stehen die Gateway-Pfade des Frontends
(`/otel/v1/traces`, `/otel/v1/metrics`, `/otel/v1/logs`) seit
dem Auth-Fix hinter der Session-Prüfung: Anonyme Anfragen
antworten `401` mit Bearer-Challenge, bevor der
OTLP-Handler läuft, und verändern weder die angenommenen
noch die fehlgeschlagenen Span-Zähler. Offen ohne Session
bleiben nur `/healthz` und `/api/health`.

Das Frontend betreibt zusätzlich ein TCP-Relay von Port `4317` zum
Collector-gRPC-Endpunkt. Schlägt der Verbindungsaufbau zum Collector fehl,
meldet `run_grpc_relay` (`services/frontend/src/otel.rs`) den Fehler an
seinen Aufrufer, statt die Verbindung schweigend zu verwerfen.
`main.rs` startet nicht `run_grpc_relay` direkt, sondern
`run_grpc_relay_with_restart` (`services/frontend/src/main.rs:50`):
Diese Schleife startet das Relay nach jedem Fehler mit begrenztem
Backoff neu (Start 250 ms, exponentiell wachsend bis 30 s) und meldet
jeden Fehlschlag mit Versuchszahl auf `stderr`. Ein Connect-Fehler
beendet das Relay daher nicht mehr dauerhaft; es läuft weiter, sobald
der Collector wieder erreichbar ist — die übrigen Frontend-Dienste
laufen ohnehin weiter.

`GET /api/health` weist `collector_healthy`,
`accepted_spans`, `failed_spans`, `accepted_metric_points` und
`accepted_log_records` aus. Der HTTP-Readiness-Status richtet sich ausschließlich
nach Datenbank und Redis; Collector-Status und Signalzähler bleiben separat.
Die E2E-Prüfung verlangt für den vollständigen Ablauf angenommene Traces,
Metrikpunkte und LogRecords sowie `failed_spans == 0`.

## Bedienung

Der interaktive Collector-Viewer heißt `calc-oteltui`. Start und Stopp des
Compose-Stacks sowie das Öffnen des Terminals sind in
[SPECS.md](SPECS.md#9-skripte-und-hooks) beschrieben. Die Collector-Konfiguration
kann im laufenden Container validiert und per `SIGHUP` neu geladen werden;
ein Container-Neustart ist dafür nicht erforderlich.
