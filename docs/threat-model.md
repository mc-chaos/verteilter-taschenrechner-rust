# Threat-Model für alle Architektur-Bestandteile

[README.md](../README.md) → [docs/index.md](index.md) →
**threat-model.md**

Alle Bestandteile aus `podman-compose.yml` und
[architecture-diagrams.md](architecture-diagrams.md).
Mechanismen im Detail: [security-architecture.md](security-architecture.md)
und [security.md](security.md).

## Annahmen und Grenzen

Anonyme Nutzung ohne Konten ist gewollt
([pdr-0001-anonymer-dezimalrechner.md](pdr-0001-anonymer-dezimalrechner.md)).
Vertraut werden Host, Loopback-Bindung und die Trennung
`edge_net`/`core_net`. Hinzu kommt das interne
`metrics_net` (`172.30.77.0/24`, ohne Host-Port): Es
enthält nur `webui` und `otel-collector`; darüber läuft
ausschließlich der Scrape von `/nginx_status`
(`stub_status`) durch den Collector. Die
`allow`-Liste in `services/webui/nginx.conf` umfasst
bewusst das ganze Subnetz (`allow 172.30.77.0/24` mit
`deny all`) statt nur der Collector-Adresse: Compose
vergibt die Adressen dynamisch (im Netz ist nur das
Subnetz statisch festgelegt, keine Adresse je Dienst);
eine Verengung auf die Collector-Adresse erforderte
statische IPs. Nicht vertraut wird dem Browser und
jeder Eingabe über die API-Grenze.

## Bedrohungen je Bestandteil

Je Bestandteil: Bedrohung, Gegenmaßnahme (Ist), Restgrenze.

- **`webui`/Nginx:** Überlast und unerlaubte Pfade.
  Rate-Limits, exakte Routen, sonst `404`, Security-Header;
  `/nginx_status` nur aus dem `metrics_net`
  (`allow 172.30.77.0/24`, `deny all`).
  Rest: Loopback-Port bleibt offen.
- **`frontend`:** Ungültige Eingabe und Überlast.
  Validierung in `calc-core`, Limits, SOAP-Timeouts.
  Rest: keine Nutzer-Auth (Design).
- **`frontend` OTLP:** Payload-Flut. 256 KiB, POST-only,
  `413` im Gateway. Rest: internes Relay ohne Auth.
- **`backend` SOAP:** XXE/DTD und Riesen-XML.
  `DOCTYPE`-Ablehnung, 64 KiB, strikte Struktur.
  Rest: Parser hängt an der `quick-xml`-Konfiguration.
- **`backend` Worker:** Überlast-Angriff. 16 parallel,
  128 pending, sonst `503`. Rest: keine Fairness je Nutzer.
- **`db`:** Unbefugter Zugriff und Injection. Passwörter
  zur Laufzeit, `NUMERIC`, Constraints, UUID. Rest: kein
  `cap_drop`.
- **`mq` (Redis):** Fremdlesen der Streams.
  `--requirepass`, nur `core_net`, TTL 60 s.
  Rest: Klartext im internen Netz.
- **`otel-collector`:** Datenflut und Debug-Leak. Nur
  intern, `memory_limiter`, Debug-Exporter aus;
  der `nginx`-Receiver scrapt `/nginx_status` über das
  interne `metrics_net`.
  Rest: `tls.insecure` zu `oteltui`.
- **`oteltui`:** Einsicht in Telemetrie. Nur `core_net`,
  TTY, kein Host-Port. Rest: Wer das TTY hat, sieht alles.
- **`calc-core`:** Falsche Dezimalregeln. Geteilte
  Validierung, Unit-Tests, TDD. Rest: Vertrag nur per
  Tests gesichert.
- **Skripte/Host:** Secret-Leak und falscher Start.
  `chmod 600` bei Init, `${VAR:?…}`, Fail-fast.
  Rest: `local-secrets.conf` lokal nötig.
- **Images:** `latest` und Supply-Chain. Gepinnte Tags
  und `@sha256:`-Digests in allen `FROM`-Zeilen der
  Containerfiles (`db`, `backend`, `frontend`, `webui`)
  sowie in den Compose-Images (Redis, Collector,
  `oteltui`).
  Kein Signatur-Check – begründet (`TASK-24`,
  Mensch; F-37 in [findings.md](findings.md)):
  Das Digest-Pinning ist die durchgesetzte
  Integritätskontrolle; ein Signatur-Check
  setzte eine Signatur-Infrastruktur (Trust
  Root, `cosign`/policy-controller, Netz für
  Rekor) voraus, die dieses Referenzprojekt
  ohne Remote und CI nicht betreibt. Das
  Restrisiko ist für den Referenzbetrieb
  benannt und akzeptiert.
- **Verlauf global:** Mitnutzer sehen Einträge. Keine
  Gegenmaßnahme (Produktentscheidung). Rest: kein
  Datenschutz je Nutzer.

## Übergreifend

- **Spoofing intern:** Dienste authentifizieren sich
  untereinander nur über Netz und Passwörter von DB/Redis;
  SOAP- und REST-Grenzen im Netz sind ohne Token.
- **Denial of Service:** Begrenzt durch Nginx-Limits,
  Worker-Semaphore, Stream-TTL und Collector-Limiter;
  ein Host-Angreifer auf Loopback ist außerhalb des Modells.
- **Manipulation:** DB-Constraints und Feldreihenfolge im
  Stream verhindern stille Abweichung von Ergebnis und
  Verlauf; Zeitstempel kommen von der Datenbank (`NOW()`).
- **Auskunft:** Logs und Telemetrie führen keine Secrets
  und keine unnötigen personenbezogenen Daten; Berechnungen
  selbst sind anonym, aber für Mitnutzer im Verlauf sichtbar.

Offene Punkte sind als Restgrenzen benannt, nicht behoben:
DB-`cap_drop`-Ausnahme und internes `tls.insecure`. Neue
Befunde werden im Task vor
dem Merge dokumentiert ([security.md](security.md#sicherheitsbefunde)).
