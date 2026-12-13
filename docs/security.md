# Sicherheit

[README.md](../README.md) → [docs/index.md](index.md) → **security.md**

Verbindliche Sicherheitsregeln für Projekt und Laufzeit.
Rückverweis: [AGENTS.md](../AGENTS.md).

## Exposition und Netzsegmentierung

- Einziger Host-Port ist die WebUI auf Loopback
  (`WEBUI_PORT` aus `config/local-secrets.conf`, Standard `8080`):
  `http://localhost:8080` im Standardfall.
- `edge_net` enthält ausschließlich `webui` und `frontend`.
- `core_net` enthält `frontend`, `backend`, `db`, `mq`, `otel-collector` und
  `oteltui`.
- `metrics_net` (intern, `172.30.77.0/24`) enthält nur `webui` und
  `otel-collector`; es hat keinen Host-Port. Vorgesehen ist darüber der
  `stub_status`-Scrape des Collectors, erzwungen ist diese exklusive
  Nutzung nicht: Der Collector bindet OTLP (4317/4318), den Healthcheck
  (13133) und die Prometheus-Metriken (8888) auf `0.0.0.0`, und Nginx
  schützt `/nginx_status` nur per `allow`/`deny` auf das Subnetz.
- Frontend, Backend, Datenbank, Redis und Collector sind nicht direkt vom Host
  erreichbar.
- Nginx gibt nur API- und exakt definierte OTLP-Routen frei. Nicht erlaubte
  `/otel/`-Pfade liefern `404`.

## Secrets und sensible Daten

- Keine Passwörter, Tokens, API-Keys, privaten Schlüssel oder rohen IP-Adressen
  ins Repository, in Dokumentation oder Logs schreiben.
- Versioniert wird ausschließlich `config/env-template` mit
  `<PLATZHALTER>`-Werten. Lokale Werte stehen nur in
  `config/local-secrets.conf`, die gitignored ist. Beim Start über
  `scripts/stack-up.sh` werden die Werte in die Prozessumgebung geladen;
  Compose interpoliert sie per `${VAR:?…}` nur für die jeweils benötigten
  Schlüssel in die Dienste. Ein `env_file` wird nicht verwendet.
- Commit-Hooks prüfen den gestagten Inhalt auf bekannte Schlüsselpräfixe,
  private Schlüssel und Secret-Zuweisungen. Ein Treffer blockiert den Commit.
- Logs enthalten keine Secrets oder unnötigen personenbezogenen Daten.

## XML und SOAP

SOAP-XML darf ausschließlich mit einem Parser verarbeitet werden, der
`DOCTYPE` und externe Entitäten ablehnt. Die Rust-Entscheidung nutzt
`quick-xml`; der Parser muss DTD-/Entity-Verarbeitung explizit abweisen. Das
SOAP-Request-Limit beträgt 64 KiB. Wohlgeformtheit, SOAP-1.1-Envelope,
Namespaces, Pflichtfelder, UUID und fachliche Werte werden geprüft.

## Container-Härtung

- Container-Images sind gepinnt; `latest` ist unzulässig.
- WebUI, Frontend und Backend laufen non-root, mit schreibgeschütztem Root-
  Dateisystem, `/tmp` als `tmpfs`, verworfenen Capabilities und
  `no-new-privileges`.
- Collector läuft mit UID `10001`, schreibgeschütztem Dateisystem, ohne
  Capabilities und mit `no-new-privileges`.
- `oteltui` läuft non-root, schreibgeschützt, mit `/tmp` als `tmpfs`, ohne
  Capabilities und mit `no-new-privileges`.
- Redis läuft schreibgeschützt mit `/tmp` als `tmpfs` und Passwortschutz.
- Datenbankdaten liegen in einem Named Volume; die Datenbank setzt nur
  `no-new-privileges` und kein `cap_drop: [ALL]`, weil der Root-Einstiegspunkt
  des `postgres`-Images `CHOWN`/`SETUID`/`SETGID` benötigt, um das
  Datenverzeichnis zu übernehmen und auf den `postgres`-Benutzer zu wechseln.
- Die Host-Auth-Methode des `db`-Dienstes ist im Compose-Stack explizit
  gepinnt: `POSTGRES_HOST_AUTH_METHOD=scram-sha-256` in
  `podman-compose.yml` schreibt `host all all all scram-sha-256` in die
  `pg_hba.conf`. Die TCP-Login-Prüfung in `scripts/stack-up.sh` verlässt
  sich darauf. Der Laufzeit-Test `db_init_runtime.bats` pinnt zusätzlich
  `--auth-host=scram-sha-256` für seinen ephemeren Container.
- SELinux-Bind-Mounts tragen `:Z`; derselbe Host-Pfad wird nicht gleichzeitig
  mit `:Z` in mehrere Container eingebunden.
- Compose-Healthchecks prüfen Datenbank, Redis, Frontend und Backend; Nginx
  stellt `/healthz` bereit.

UIDs: WebUI `101`, Backend und Frontend `10001`, Collector `10001:10001`,
`oteltui` non-root. Interne Dienste erhalten keine Host-Port-Bindung.

## Rate-Limits und OTLP

- `/api/`: `30r/s`, Burst 60, `nodelay`; bei Überlast `429`.
- Jede exakte OTLP-Route ist POST-only, begrenzt den Body auf 256 KiB und
  verwendet eine eigene Rate-Limit-Zone mit `30r/s`, Burst 60,
  `nodelay`.
- Für OTLP-Ingest sind Nginx-Tracing und Trace-Kontext-Verarbeitung
  ausgeschaltet. Unbekannte `/otel/`-Pfade fallen nicht auf statische
  Auslieferung zurück.
- Der Collector ist ausschließlich im internen Netz erreichbar. Der optionale
  Debug-Exporter ist standardmäßig deaktiviert.

## Vertiefung (M10, AC4)

- [security-architecture.md](security-architecture.md) —
  Vertrauensgrenzen und Schutzmechanismen je Schicht.
- [threat-model.md](threat-model.md) — Bedrohungen für alle
  Architektur-Bestandteile inklusive Restgrenzen.

## Sicherheitsbefunde

Sicherheitsbefunde werden im Task dokumentiert und vor dem Merge behoben. Bei
Unsicherheit wird die Arbeit blockiert und der Orchestrator informiert.
