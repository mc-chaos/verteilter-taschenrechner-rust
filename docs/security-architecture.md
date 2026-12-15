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
    H["Host Loopback<br/>WEBUI_PORT (TLS)"]
    subgraph EDGE["edge_net"]
        W["webui / Nginx<br/>(TLS-Terminierung)"]
        F["frontend / BFF"]
    end
    subgraph CORE["core_net (intern)"]
        BE["backend"]
        DB["db"]
        MQ["mq"]
        OC["otel-collector"]
    end
    subgraph AUTH["auth_net (intern, ohne Host-Port)"]
        RA["rauthy (IdP)"]
        CA["step-ca (Dev-CA)"]
    end
    B --> H --> W --> F --> BE
    F --> DB
    F --> MQ
    BE --> DB
    BE --> MQ
    F --> OC
    DB --> OC
    OC -.->|"metrics_net: /nginx_status-Scrape"| W
    W -->|"HTTPS: /auth/v1/ (Allowlist)"| RA
    CA -.->|"Leaf-Zertifikate"| W
    F -->|"Token/Introspektion/Exchange"| RA
    BE -->|"JWKS/Token"| RA
    OC -.->|"OIDC gegen IdP-JWKS"| RA
```

Zusätzlich teilen `webui` und `otel-collector` das interne
`metrics_net` (`172.30.77.0/24`, kein Host-Port); darüber
läuft der `stub_status`-Scrape des Collectors von `webui`.

Das interne `auth_net` (ohne Host-Port) enthält `rauthy`,
`step-ca`, `webui`, `frontend`, `backend` und
`otel-collector`. `rauthy` und `step-ca` sind vom Host aus
nicht direkt erreichbar; `nginx` reicht unter `/auth/v1/`
nur die Allowlist-Pfade an den IdP durch und terminiert
davor TLS mit einem `step-ca`-Leaf.

Grenzregeln: Nur der Loopback-Port der WebUI erreicht den
Host (TLS, Standard `8443`). Alles in `core_net` ist nur
über `frontend` erreichbar. Maßgeblich ist
[PDR-002](pdr-0002-auth-rollen-und-per-user-historie.md)
statt der historischen Anonymität aus PDR-0001: Login nur
über Rauthy, Rollen `admin`/`user` aus dem Token,
`owner=sub` serverseitig erzwungen und Historie je Nutzer
(`user`: neueste 10 eigene; `admin`: Union, höchstens 30).
Die Berechnung selbst liefert nur das Ergebnis; die
persistierte Historie ist dagegen dem `sub` zugeordnet.
Ohne Session sind weder Rechnen noch Historie verfügbar –
einzig `/healthz` und `/api/health` bleiben offen.

## Schutzmechanismen je Schicht

| Schicht | Mechanismus (Ist-Zustand) |
|---|---|
| Netz | Vier Bridge-Netze (`edge_net`, `core_net`, internes `metrics_net` nur WebUI/Collector, internes `auth_net` mit `rauthy`/`step-ca` ohne Host-Port), nur WebUI-Host-Port auf Loopback |
| Gateway | Nginx: TLS-Terminierung (`step-ca`-Leaf), `/api/`, exakte OTLP-Pfade und `/auth/v1/`-Allowlist, Rest `404`/`403` |
| Rate-Limit | `30r/s`, Burst 60, `nodelay`; OTLP je Route, POST-only |
| Größenlimits | SOAP 64 KiB, OTLP 256 KiB (Frontend `413`) |
| XML | Parser lehnt `DOCTYPE`/DTD und externe Entitäten ab |
| Fachlich | Dezimal-Validierung, ±10¹², max. 10 Stellen, kein `/0` |
| Worker | 16 parallel, 128 pending; voll ⇒ `503` statt Annahme |
| Secrets | Nur Laufzeit aus `local-secrets.conf`, kein `env_file` |
| Container | Gepinnte Tags; non-root, `read_only` und `cap_drop: [ALL]` bei WebUI, Frontend, Backend, Collector und `oteltui`; Ausnahmen: `db` (kein `cap_drop`, kein `read_only`/`tmpfs`, Root-Einstiegspunkt) und `mq` (kein expliziter non-root-`user` in Compose, aber `read_only`, `/tmp` als `tmpfs`, `cap_drop: [ALL]`) — Details in [security.md](security.md#container-härtung) |
| DB | Passwort-Auth, Rollentrennung (Migrator: DDL, Frontend: lesend, Backend: schreibend/Retention, `pg_monitor`: nur lesend), Volume |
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
- Interne Dienste prüfen Tokens je Komponente selbst
  (`iss`, `exp`, eigene `aud`, `typ` `at+jwt`); `nginx`
  reicht den OTLP-`Authorization`-Header nur durch. Die
  Netztrennung bleibt Defense-in-Depth, die meisten
  internen Strecken bleiben Klartext-HTTP.

## Secrets und Logs

Versioniert ist nur `config/env-template` mit Platzhaltern.
`scripts/stack-up.sh` lädt `config/local-secrets.conf` in die
Prozessumgebung; Compose interpoliert `${VAR:?…}` je Dienst.
Logs enthalten keine Secrets; Telemetrie-Attribute bleiben
auf Ereignis, Operator und `calculation_id` begrenzt
([observability.md](observability.md#logs)).
