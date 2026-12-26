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
Host (TLS, Standard `8140`, aus dem bestätigten Port-Block
`8140`–`8149`). Alles in `core_net` ist nur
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

| Schicht | Mechanismus (normativer Vertrag) |
|---|---|
| Netz | Vier Bridge-Netze (`edge_net`, `core_net`, internes `metrics_net` nur WebUI/Collector, internes `auth_net` mit `rauthy`/`step-ca` ohne Host-Port), nur WebUI-Host-Port auf Loopback |
| Gateway | Nginx: TLS-Terminierung (`step-ca`-Leaf), `/api/`, exakte OTLP-Pfade und `/auth/v1/`-Allowlist, Rest `404`/`403` |
| Rate-Limit | `30r/s`, Burst 60, `nodelay`; OTLP je Route, POST-only |
| Größenlimits | gRPC-Nachricht 64 KiB, OTLP 256 KiB (Frontend `413`) |
| Backend-Aufruf | gRPC/h2c nur im isolierten `core_net`; Bearer-Token mit `typ=at+jwt`, `aud=backend`; fehlend/ungültig ergibt `UNAUTHENTICATED` |
| Fachlich | Dezimal-Validierung, ±10¹², max. 10 Stellen, kein `/0` |
| Worker | 16 parallel, 128 pending; volles Pending-Limit ⇒ `RESOURCE_EXHAUSTED` statt Annahme |
| Secrets | Nur Laufzeit aus `local-secrets.conf`, kein `env_file` |
| Container | Gepinnte Tags; non-root, `read_only` und `cap_drop: [ALL]` bei WebUI, Frontend, Backend, Collector und `oteltui`; Ausnahmen: `db` (kein `cap_drop`, kein `read_only`/`tmpfs`, Root-Einstiegspunkt) und `mq` (kein expliziter non-root-`user` in Compose, aber `read_only`, `/tmp` als `tmpfs`, `cap_drop: [ALL]`) — Details in [security.md](security.md#container-härtung) |
| DB | Passwort-Auth, Rollentrennung (Migrator: DDL, Frontend: lesend, Backend: schreibend/Retention, `pg_monitor`: nur lesend), Volume |
| Redis | `--requirepass`, keine Persistenz, Stream-TTL 60 s |
| Collector | Nur intern, `memory_limiter` 128 MiB, Debug aus |

Der aktuelle Quellstand verwendet beim Backend-Aufruf noch SOAP. Die
gRPC-Sicherheitsregeln in dieser Tabelle beschreiben den beschlossenen
Zielvertrag; die Implementierung ist Gegenstand von `TASK-88`. TLS für interne
Strecken bleibt eine separate offene Entscheidung.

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

## Restrisiken und Grenzen

Die folgenden Grenzen sind im Bedrohungsmodell benannt; die
Detailbegründung steht dort.

- **OTLP-Kette:** `nginx` prüft OTLP-Tokens nicht selbst, sondern
  reicht den `Authorization`-Header an Frontend und Collector durch
  (`docs/threat-model.md:74-76`, `:204-206`). Die Gateway-Pfade
  verlangen eine Session und antworten anonym mit `401`
  (`docs/threat-model.md:88-90`). Die OTLP-Receiver des Collectors
  verlangen per OIDC-Extension ein Token für die Audience
  `otlp-collector` und verwerfen ungültige oder fehlende Tokens still;
  die Berechnung läuft weiter (`docs/threat-model.md:122-129`).
- **`metrics_net` vorgesehen, nicht erzwungen:** Das Netz ist für
  `webui` und den Collector vorgesehen, aber der Collector bindet OTLP
  (4317/4318), den Healthcheck (13133) und die Prometheus-Metriken
  (8888) auf `0.0.0.0`; `/nginx_status` schützt Nginx nur per
  `allow`/`deny` auf das Subnetz (`docs/threat-model.md:20-36`).
- **Kein Rate-Limit an `/auth/v1/`:** Bei geleaktem
  `otp_resend`-Code droht eine Mail-Flut, aber kein Account-Takeover
  (`docs/threat-model.md:147-152`, `:207-212`).
- **`admin`-Historie:** `admin`-Einträge bleiben ungetrimmt und können
  unbegrenzt wachsen (`docs/threat-model.md:192-194`). Nach einem neuen
  Rauthy-Volume ändert sich die `admin`-Sub; die Zuordnung herrenloser
  Alt-Einträge ist erneut zu prüfen (`docs/threat-model.md:150-152`).
- **Images und Zertifikate:** Es gibt keine Signaturprüfung der
  Container-Images; das Restrisiko ist für den Referenzbetrieb benannt
  und akzeptiert (`docs/threat-model.md:168-182`). Die Erneuerung des
  `nginx`-Leafs braucht die Provisioner-Credentials zur Laufzeit; läuft
  sie nicht, laufen die Leaf-Zertifikate nach etwa 24 h ab
  (`docs/threat-model.md:158-161`).
- **`issuer-proxy`:** Die OIDC-Discovery des Collectors läuft über den
  `issuer-proxy` gegen die `step-ca`-Root
  (`docs/threat-model.md:125-128`).

## Secrets und Logs

Versioniert ist nur `config/env-template` mit Platzhaltern.
`scripts/stack-up.sh` lädt `config/local-secrets.conf` in die
Prozessumgebung; Compose interpoliert `${VAR:?…}` je Dienst.
Logs enthalten keine Secrets; Telemetrie-Attribute bleiben
auf Ereignis, Operator und `calculation_id` begrenzt
([observability.md](observability.md#logs)).
