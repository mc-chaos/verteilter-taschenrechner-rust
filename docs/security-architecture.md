# Security-Architektur

[README.md](../README.md) → [docs/index.md](index.md) →
**security-architecture.md**

Schutzmechanismen und Grenzen des Ist-Zustands auf Basis von
`podman-compose.yml`, `services/webui/nginx.conf` und
[SPECS.md](SPECS.md#6-container-topologie-und-härtung).
Die verbindlichen Regeln stehen in [security.md](security.md);
das Bedrohungsmodell in [threat-model.md](threat-model.md).

## Vertrauensgrenzen

```mermaid
flowchart LR
    B["Browser<br/>(nicht vertraut)"]
    H["Host Loopback<br/>WEBUI_PORT"]
    subgraph EDGE["edge_net"]
        W["webui / Nginx"]
        F["frontend"]
    end
    subgraph CORE["core_net (intern)"]
        BE["backend"]
        DB["db"]
        MQ["mq"]
        OC["otel-collector"]
    end
    B --> H --> W --> F --> BE
    F --> DB
    F --> MQ
    BE --> DB
    BE --> MQ
    F --> OC
    DB --> OC
    OC -.->|"metrics_net: /nginx_status-Scrape"| W
```

Zusätzlich teilen `webui` und `otel-collector` das interne
`metrics_net` (`172.30.77.0/24`, kein Host-Port); darüber
läuft der `stub_status`-Scrape des Collectors von `webui`.

Grenzregeln: Nur der Loopback-Port der WebUI erreicht den
Host. Alles in `core_net` ist nur über `frontend`
erreichbar. Anonymität ist Produktentscheidung
([pdr-0001-anonymer-dezimalrechner.md](pdr-0001-anonymer-dezimalrechner.md)):
Es gibt keine Konten und keine Authentifizierung der Nutzer;
der Schutz zielt auf Eingaben, Daten und interne Dienste.

## Schutzmechanismen je Schicht

| Schicht | Mechanismus (Ist-Zustand) |
|---|---|
| Netz | Drei Bridge-Netze (`edge_net`, `core_net`, internes `metrics_net` nur WebUI/Collector), nur WebUI-Host-Port auf Loopback |
| Gateway | Nginx: `/api/` und exakte OTLP-Pfade, Rest `404` |
| Rate-Limit | `30r/s`, Burst 60, `nodelay`; OTLP je Route, POST-only |
| Größenlimits | SOAP 64 KiB, OTLP 256 KiB (Frontend `413`) |
| XML | Parser lehnt `DOCTYPE`/DTD und externe Entitäten ab |
| Fachlich | Dezimal-Validierung, ±10¹², max. 10 Stellen, kein `/0` |
| Worker | 16 parallel, 128 pending; voll ⇒ `503` statt Annahme |
| Secrets | Nur Laufzeit aus `local-secrets.conf`, kein `env_file` |
| Container | Gepinnte Tags; non-root, `read_only` und `cap_drop: [ALL]` bei WebUI, Frontend, Backend, Collector und `oteltui`; Ausnahmen: `db` (kein `cap_drop`, kein `read_only`/`tmpfs`, Root-Einstiegspunkt) und `mq` (kein expliziter non-root-`user` in Compose, aber `read_only`, `/tmp` als `tmpfs`, `cap_drop: [ALL]`) — Details in [security.md](security.md#container-härtung) |
| DB | Passwort-Auth, `pg_monitor`-Rolle nur lesend, Volume |
| Redis | `--requirepass`, keine Persistenz, Stream-TTL 60 s |
| Collector | Nur intern, `memory_limiter` 128 MiB, Debug aus |

Ausnahmen und benannte Grenzen:

- `db` setzt kein `cap_drop: [ALL]`, weil der
  PostgreSQL-Einstiegspunkt `CHOWN`/`SETUID`/`SETGID`
  braucht; `no-new-privileges` gilt auch dort
  ([security.md](security.md#container-härtung)).
- Die Host-Auth-Methode der Datenbank ist im Compose-Stack
  gepinnt (`POSTGRES_HOST_AUTH_METHOD=scram-sha-256` in
  `podman-compose.yml`); sie schreibt die `pg_hba`-Host-Zeile
  explizit, statt sich auf den Image-Standard zu verlassen.
- Collector-Export und PostgreSQL-Receiver nutzen intern
  `tls.insecure: true`; das Netz `core_net` ist die Grenze,
  nicht TLS auf diesen Strecken.
- Interne Dienste (SOAP, REST im Netz, OTLP-Gateway) haben
  keine eigene Authentifizierung; sie vertrauen der
  Netztrennung.

## Secrets und Logs

Versioniert ist nur `config/env-template` mit Platzhaltern.
`scripts/stack-up.sh` lädt `config/local-secrets.conf` in die
Prozessumgebung; Compose interpoliert `${VAR:?…}` je Dienst.
Logs enthalten keine Secrets; Telemetrie-Attribute bleiben
auf Ereignis, Operator und `calculation_id` begrenzt
([observability.md](observability.md#logs)).
