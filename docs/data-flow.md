# Datenflussdiagramm (Ende zu Ende)

[README.md](../README.md) → [docs/index.md](index.md) →
**data-flow.md**

Der Fluss folgt [SPECS.md](SPECS.md#5-asynchroner-ablauf-und-datenhaltung)
und [architecture.md](architecture.md#datenfluss). Zeichnung der
Containergrenzen: [architecture-diagrams.md](architecture-diagrams.md).
Das Diagramm zeigt den aktiven REST-zu-gRPC-Ablauf. Der Backend-SOAP-Endpunkt
mit WSDL bleibt bestehen, wird vom Frontend für Berechnungsaufträge aber nicht
mehr verwendet.

## Hauptfluss einer Berechnung

```mermaid
sequenceDiagram
    participant U as Browser/WebUI
    participant N as Nginx (webui)
    participant F as Frontend
    participant B as Backend
    participant W as Worker
    participant DB as PostgreSQL
    participant MQ as Redis Stream

    U->>N: POST /api/calculate (JSON)
    N->>F: Proxy /api/ mit Rate-Limit
    F->>F: Validieren, UUIDv4 vergeben
    F->>B: gRPC SubmitCalculation
    B->>B: Validieren, Worker einreihen
    B-->>F: status="accepted"
    W->>W: Dezimal rechnen (calc-core)
    W->>DB: INSERT calculations
    DB-->>W: Commit bestaetigt
    W->>MQ: XADD calc:result:id (MAXLEN 1)
    MQ-->>F: XREAD COUNT 1 BLOCK 5000
    F-->>U: Ergebnis als JSON
    U->>N: GET /api/history
    N->>F: Proxy /api/
    F->>DB: Letzte 10 (created_at DESC, id DESC)
    F-->>U: Verlauf als JSON
```

Verbindliche Reihenfolge: DB-Commit **vor**
Stream-Publikation. Erst danach kann das Frontend das
Ergebnis lesen, und der Verlauf ist dann bereits lesbar.

## Fehler- und Grenzfälle

| Fall | Ergebnis |
|---|---|
| Ungültige Eingabe (REST/gRPC) | gRPC `INVALID_ARGUMENT`, Ablehnung ohne DB-Eintrag |
| Worker-Pending voll (128) | gRPC `RESOURCE_EXHAUSTED` |
| DB-Fehler nach Annahme | Fehler-Event im Stream, HTTP `502` |
| Stream-Publikation schlägt fehl | Kein bestätigter Ergebnisweg |
| Kein Stream-Eintrag in 5000 ms | HTTP `504` |
| Redis-Lesefehler | HTTP `502` |
| gRPC-Timeout (Connect 1 s, Read 2 s) | REST `502`; SOAP-Präfix bleibt aus Kompatibilitätsgründen erhalten |

Der Frontend-Client sendet einen vorhandenen `traceparent` als gRPC-Metadatum.
Der Backend-gRPC-Handler liest das Metadatum derzeit nicht aus und reicht daher
keinen Trace-Kontext an Worker und Redis-Stream weiter.

Der Stream-Key ist `calc:result:<calculation_id>` mit
`MAXLEN 1` und `EXPIRE 60`; Erfolg, DB-Fehler und
Fehler-Payloads haben feste Feldreihenfolgen
([SPECS.md](SPECS.md#redis-streamvertrag)).

## Telemetrie-Fluss (parallel)

- Browser-OTLP (POST `/otel/v1/traces|metrics|logs`, max.
  256 KiB) läuft über Nginx ins Frontend-Gateway und von
  dort an den Collector (`:4318` HTTP, `:4317` gRPC-Relay).
  Nginx reicht den `Authorization`-Header nur durch; die
  Gateway-Pfade sind sessiongeschützt (anonym `401` mit
  `Bearer`-Challenge), und die OTLP-Receiver prüfen die
  Produzenten-Tokens per OIDC (Audience `otlp-collector`).
  Ungültige Telemetrie wird verworfen, die Berechnung läuft
  weiter (`TASK-54.1.1` F-10, `TASK-55.2.1`).
- Nginx exportiert seine Spans per gRPC an das Frontend
  (`frontend:4317` in `services/webui/nginx.conf`).
- PostgreSQL exportiert Traces und Logs per `pg_otel` an
  `otel-collector:4318`; der Collector sammelt zusätzlich
  PostgreSQL- und Redis-Servermetriken alle 30 s.
- Exportziel des Collectors ist `oteltui:4317` im internen
  Netz. Details: [observability.md](observability.md).
