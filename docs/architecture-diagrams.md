# Architekturzeichnungen: Infrastruktur und Services

[README.md](../README.md) → [docs/index.md](index.md) →
**architecture-diagrams.md**

Zwei getrennte Mermaid-Zeichnungen auf Basis von
`podman-compose.yml`, [SPECS.md](SPECS.md#6-container-topologie-und-härtung)
und [architecture.md](architecture.md). Der Ende-zu-Ende-Fluss
steht in [data-flow.md](data-flow.md).
Das Diagramm zeigt die aktive gRPC-Integration zwischen Frontend und Backend.
Der Backend-SOAP-Endpunkt mit WSDL bleibt zusätzlich bestehen, wird vom
Frontend aber nicht mehr verwendet.

## Infrastruktur (Container und Netze)

Nur `webui` veröffentlicht einen Host-Port (Loopback,
Standard `8140` mit TLS). `frontend` ist die einzige Brücke zwischen
`edge_net` und `core_net`. Zusätzlich teilen `webui` und
`otel-collector` das interne `metrics_net`.

```mermaid
flowchart LR
    subgraph HOST["Host (Loopback)"]
        B["Browser"]
    end
    subgraph EDGE["edge_net (Bridge)"]
        W["webui<br/>Nginx, TLS 8140"]
        F["frontend<br/>8000, Relay 4317"]
    end
    subgraph CORE["core_net (Bridge)"]
        BE["backend<br/>SOAP + health 8001, gRPC 50051"]
        DB[("db<br/>PostgreSQL 5432")]
        MQ[("mq<br/>Redis 6379")]
        OC["otel-collector<br/>4317, 4318"]
        OT["oteltui<br/>4317"]
    end
    subgraph METRICS["metrics_net (Bridge, intern)"]
        W2["webui<br/>/nginx_status"]
        OC2["otel-collector"]
    end
    B -->|"https://localhost:8140"| W
    W -->|"/api/, /otel/v1/*"| F
    F <-->|"gRPC / HTTP/2 (h2c)"| BE
    BE --> DB
    BE --> MQ
    F --> MQ
    F --> DB
    F -->|"OTLP"| OC
    DB -->|"pg_otel"| OC
    OC2 -->|"stub_status-Scrape"| W2
    W -.-> W2
    OC -.-> OC2
    OC --> OT
    DB --- V[("Volume<br/>calc_pgdata")]
```

Lesart: Backend, Datenbank, Redis, Collector und `oteltui`
hängen in `core_net` und sind vom Host nicht direkt
erreichbar; `webui` und Collector hängen zusätzlich im
internen `metrics_net` (die gestrichelten Kanten verbinden
die beiden Darstellungen derselben Container). Die Härtung je Dienst steht in
[security.md](security.md#container-härtung).

## Services (Komponenten im Dienst)

Die Rust-Dienste teilen sich `crates/calc-core`; die WebUI ist
statisch und wird von Nginx ausgeliefert.

```mermaid
flowchart TD
    UI["WebUI statisch<br/>index.html, app.js"]
    NG["Nginx<br/>Proxy + Rate-Limits"]
    subgraph FE["services/frontend (Rust)"]
        API["REST-API<br/>/api/calculate, history"]
        SC["gRPC-Client"]
        RR["Redis-Reader<br/>XREAD"]
        DR["DB-Reader<br/>Verlauf"]
        GW["OTLP-Gateway<br/>+ TCP-Relay 4317"]
    end
    subgraph BE2["services/backend (Rust)"]
        SS["gRPC-Service<br/>CalculatorService"]
        WK["Worker<br/>16 parallel, 128 pending"]
        PS["Postgres-Store"]
        RP["Redis-Publisher"]
    end
    CORE["crates/calc-core<br/>Dezimal, Validierung"]
    DB[("calculations")]
    MQ[("calc:result:&lt;id&gt;")]
    OC["otel-collector"]
    UI --> NG --> API
    API --> SC --> SS
    SS --> WK --> PS --> DB
    WK --> RP --> MQ
    RR --> API
    MQ --> RR
    DR --> DB
    API --> CORE
    SS --> CORE
    GW --> OC
    NG -->|"OTLP"| GW
```

Die Modulnamen entsprechen den Dateien unter
`services/frontend/src/` und `services/backend/src/`
(zum Beispiel `grpc_client.rs`, `redis_reader.rs`,
`postgres_store.rs`, `redis_publisher.rs`). Die vollständige
Komponentenbeschreibung steht in
[process-components.md](process-components.md).
