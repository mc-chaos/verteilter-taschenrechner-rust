# services/webui/

## Responsibility

- Statische Weboberfläche des verteilten Taschenrechners (HTML, CSS, JS).
- Nginx liefert die Dateien aus und ist Reverse Proxy für API und OTLP.
- Erzeugt Browser-Telemetrie (W3C Trace-Kontext, OTLP/JSON) und exportiert
  sie über Nginx an das Collector-Gateway.
- Einziger Dienst mit Host-Port (`WEBUI_PORT`, Standard 8140, HTTPS); intern
  zusätzlich 8080 nur für `/nginx_status`.

## Design

- Reine statische Oberfläche ohne Build-Schritt: `index.html` lädt
  `styles.css` und `app.js` als ES-Modul.
- `app.js`: DOM-Logik für Formular, Ergebnis und Verlauf; kleiner Zustand
  in Modulvariablen (`isLoading`), Fehler im `#error-banner`.
- `validation.js`: UMD-Wrapper, im Browser über
  `globalThis.CalculatorValidation`, in Node über `require`. Prüft
  Dezimalzahlen, ±1 Billion, höchstens 10 Nachkommastellen und Null-Division.
- `otel-browser.js`: schlanker OTel-Exporter ohne SDK-Abhängigkeit. Baut
  Trace-Kontext, Spans, Metriken und Logs als OTLP/JSON von Hand.
- Container: `nginx-unprivileged:1.27.5-alpine-otel` mit OTel-Modul,
  unprivilegierter Nutzer 101, TLS-Port 8140 öffentlich, 8080 intern nur
  `/nginx_status`, `STOPSIGNAL SIGQUIT`; `step` 0.31.0 im Image.
- `entrypoint.sh`: stellt das Leaf-Zertifikat aus (falls leer) und erneuert
  es dauerhaft mit `step ca renew --daemon --exec "nginx -s reload"`, dann
  startet nginx.
- `nginx.conf`: `pid` und Temp-Pfade unter `/tmp`, Logs nach stdout/stderr,
  `server_tokens off`, Rate-Limit-Zonen (`30r/s`), OTel-Exporter und
  getrennte Location-Blöcke.
- `security-headers.conf` bündelt die gemeinsamen Antwort-Header, weil
  `add_header` in einem Location mit eigenem Wert nicht vererbt wird.

## Flow

- Start: `GET /` liefert `index.html` mit `Cache-Control: no-store`. Per
  `sub_filter` ersetzt Nginx das leere Trace-Meta durch
  `00-$otel_trace_id-$otel_span_id-01`.
- `app.js` liest dieses Meta bei `DOMContentLoaded`, setzt den Initial-Trace
  und lädt den Verlauf.
- Berechnen: Prüfung im Browser, dann `startNewTrace`,
  `withInteractionSpan("ui.calculate")` und `tracedFetch` auf
  `POST /api/calculate`; danach `loadRecentRecords`.
- `tracedFetch` setzt den `traceparent`-Header, erzeugt einen HTTP-Span und
  meldet Fehler als Log. Spans werden gesammelt und im `finally` gebündelt
  exportiert.
- OTLP-Export: `postJson` an `/otel/v1/traces`, `/metrics` und `/logs`; der
  Export gilt nur bei 2xx als angenommen, sonst `console.warn`.
- Nginx-Wege: `/api/` an `frontend:8000`; `/otel/v1/*` POST-only, 256 KiB,
  Rate-Limit an `frontend:8000`; übrige `/otel/`-Pfade `404`.
- Login-Wege: `/auth/v1/` an `rauthy` (Admin-Pfade `403`), die BFF-Pfade
  `/auth/login`, `/auth/logout` und `/auth/callback` an `frontend:8000`.
- `/healthz` antwortet `ok`; `/nginx_status` liefert `stub_status`-Zähler.
- Statische Assets (`css|js|mjs|ico|svg|png|woff2?`): `no-cache`, Tracing
  aus.

## Integration

- `services/frontend` ist Ziel von `/api/` und `/otel/`; dort fließen
  REST, SOAP zum Backend und OTLP zum Collector zusammen.
- Nginx exportiert eigene Spans über `frontend:4317` (gRPC-Relay) an den
  `otel-collector`.
- Der Collector scrapt `http://webui:8080/nginx_status` über `metrics_net`;
  nur dieses Netz ist erlaubt, alle anderen Quellen `deny all`.
- Netze: `edge_net` (WebUI, Frontend) und `metrics_net` (WebUI, Collector).
- Der Footer fasst die Kette zusammen: Browser → Nginx → Frontend → Backend.
