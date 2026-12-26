# Threat-Model für alle Architektur-Bestandteile

[README.md](../README.md) → [docs/index.md](index.md) →
**threat-model.md**

Alle Bestandteile aus `podman-compose.yml` und
[architecture-diagrams.md](architecture-diagrams.md).
Mechanismen im Detail: [security-architecture.md](security-architecture.md)
und [security.md](security.md).

Der gRPC-Backend-Vertrag ist beschlossen, aber noch nicht implementiert. Die
gRPC-Risiken unten beschreiben den Zielvertrag; der aktuelle Quellstand
verwendet bis `TASK-88` weiterhin SOAP.

## Annahmen und Grenzen

Maßgeblich ist seit [PDR-002](pdr-0002-auth-rollen-und-per-user-historie.md):
Login nur über Rauthy, Rollen `admin`/`user`, Historie je Nutzer.
[PDR-0001](pdr-0001-anonymer-dezimalrechner.md) (anonym, globaler
Verlauf) ist die historische Entscheidung davor. Vertraut werden
Host, Loopback-Bindung, die Trennung `edge_net`/`core_net` und das
interne `auth_net` mit `rauthy` und `step-ca` (ohne Host-Port);
`webui`, `frontend`, `backend` und der Collector hängen
dort mit. Hinzu kommt das interne
`metrics_net` (`172.30.77.0/24`, ohne Host-Port) mit nur
`webui` und `otel-collector`. Vorgesehen ist darüber der
Scrape von `/nginx_status` (`stub_status`) durch den
Collector; erzwungen ist diese exklusive Nutzung nicht:
Der Collector bindet OTLP (4317/4318), den Healthcheck
(13133) und die Prometheus-Metriken (8888) auf `0.0.0.0`,
und Nginx schützt `/nginx_status` nur per `allow`/`deny`
auf das Subnetz. Die vorgesehene Nutzung ist daher nicht
die erzwungene; Restgrenze ist die Erreichbarkeit der
Collector-Endpunkte aus dem `metrics_net`. Die
`allow`-Liste in `services/webui/nginx.conf` umfasst
bewusst das ganze Subnetz (`allow 172.30.77.0/24` mit
`deny all`) statt nur der Collector-Adresse: Compose
vergibt die Adressen dynamisch (im Netz ist nur das
Subnetz statisch festgelegt, keine Adresse je Dienst);
eine Verengung auf die Collector-Adresse erforderte
statische IPs. Nach außen terminiert `nginx` TLS auf dem
Loopback-Port (Standard `8443`) mit einem Leaf der Dev-CA
`step-ca`; intern bleiben die meisten Strecken Klartext-HTTP.
Nicht vertraut wird dem Browser und jeder Eingabe über die
API-Grenze, auch nicht einem vom Client gesetzten Eigentümer:
maßgeblich ist serverseitig `owner=sub` aus dem geprüften Token.

## Methodik

Die Bedrohungen je Bestandteil und die übergreifenden
Punkte sind den sechs STRIDE-Kategorien zugeordnet:
Spoofing (gefälschtes oder abgelaufenes Token, fremde
Audience, `id_token` als Bearer, gestohlenes Session-Cookie),
Tampering (Manipulation von Eingaben, XML, Stream- und
DB-Daten oder des Eigentümers), Repudiation (Abstreiten der
Urheberschaft; begrenzt durch `owner_sub` aus dem Token),
Information Disclosure (Einsicht in fremde Historie, Tokens
in Logs, Telemetrie und Debug-Exporter),
Denial of Service (Überlast durch Payload-, Request-
oder Worker-Flut) und Elevation of Privilege
(falsche Rolle im Token, Überschreiten von `owner=sub`,
Root-Einstiegspunkt der `db`, breite `allow`-Liste in
`metrics_net`). Schwere und Wahrscheinlichkeit werden
nur qualitativ und als ausdrücklich benannte Annahme
je Bedrohung beschrieben, nicht als Risikomatrix.

## Bedrohungen je Bestandteil

Je Bestandteil: Bedrohung, Gegenmaßnahme (Ist), Restgrenze.

- **`webui`/Nginx:** Überlast, unerlaubte Pfade,
  TLS-Bruch. Rate-Limits, exakte Routen, sonst `404`,
  Security-Header; TLS-Terminierung mit `step-ca`-Leaf,
  interne Strecke zu Rauthy per HTTPS mit Prüfung gegen
  die Dev-CA; unter `/auth/v1/` nur die Allowlist-Pfade,
  Admin-Pfade `403`; `/nginx_status` nur aus dem
  `metrics_net` (`allow 172.30.77.0/24`, `deny all`).
  Rest: Loopback-Port bleibt offen; OTLP-Token prüft
  `nginx` nicht selbst, es reicht den `Authorization`-
  Header nur durch; scheitert die Leaf-Erneuerung
  (etwa 24 h), läuft das Zertifikat ab.
- **`frontend` (BFF):** Spoofing und ungültige Eingabe.
  Login nur über die Rauthy-Seite (Code + PKCE, `state`/
  `nonce`); Session-Cookie `HttpOnly`/`Secure`/`SameSite`,
  Access-Token nur im Speicher (nie `localStorage`);
  Token-Prüfung mit `iss`, `exp`, eigener `aud`, `typ`
  `at+jwt` zuzüglich Introspektion beim Callback;
  Validierung in `calc-core`, Limits, gRPC-Timeouts.
  Rest: Sessions liegen nur im Speicher des Frontends;
  ein opaker Backend-Token ist lokal nicht prüfbar und
  wird erst vom Backend autoritativ geprüft.
- **`frontend` OTLP:** Payload-Flut und anonyme Einspeisung.
  256 KiB, POST-only, `413` im Gateway; die Routen
  verlangen eine Session und antworten anonym mit `401`;
  Frontend/Backend senden ihre Telemetrie mit eigenem
  `client_credentials`-Token (`otlp-collector`).
  Rest: ohne (gültige) Session verworfene Browser-
  Telemetrie; die Berechnung läuft weiter.
- **`backend` gRPC:** übergroße Nachrichten und Spoofing.
  64-KiB-Nachrichtengrenze; das Backend prüft das Bearer-Token selbst gegen das
  Rauthy-JWKS (`iss`, `exp`, eigene `aud`, `typ` `at+jwt`,
  Signatur); der User-Token kommt per Token-Exchange
  (`sub` bleibt, Audience `backend`); fehlender oder
  ungültiger Token ergibt `UNAUTHENTICATED`; `owner=sub`
  wird serverseitig gesetzt. Der Transport ist h2c im
  isolierten `core_net`. Rest: interne Strecke bleibt
  unverschlüsselt; TLS ist offen.
- **`backend` Worker:** Überlast-Angriff. 16 parallel,
  128 pending, sonst `RESOURCE_EXHAUSTED`; Retention (nur Rolle `user`:
  neueste 10) im selben Insert mit Advisory-Lock je
  `owner_sub`. Rest: keine Fairness je Nutzer – auch
  authentifizierte Nutzer teilen dieselbe Grenze.
- **`db`:** Unbefugter Zugriff, Injection und fremde
  Historie. Passwörter zur Laufzeit, getrennte Rollen
  (Migrator DDL, Frontend liest, Backend schreibt/
  Retention, Monitor nur lesend), `owner_sub` aus dem
  Token, `NUMERIC`, Constraints, UUID. Rest: kein
  `cap_drop`, kein `read_only`/`tmpfs`; der
  Image-Einstiegspunkt startet als Root (dokumentierte
  Ausnahme, siehe
  [security.md](security.md#container-härtung)).
- **`mq` (Redis):** Fremdlesen der Streams.
  `--requirepass`, nur `core_net`, TTL 60 s.
  Rest: Klartext im internen Netz.
- **`otel-collector`:** Datenflut, Debug-Leak und
  unauthentisierte Telemetrie. Nur intern,
  `memory_limiter`, Debug-Exporter aus; die OTLP-Receiver
  verlangen per OIDC-Extension ein Token für die Audience
  `otlp-collector` (Discovery über den `issuer-proxy`
  gegen die `step-ca`-Root); ungültige oder fehlende
  Tokens werden still verworfen, die Berechnung läuft
  weiter; der `nginx`-Receiver scrapt `/nginx_status` über das
  interne `metrics_net`. Bei Aktivierung mit
  `scripts/toggle-otel-debug.sh` sendet der Exporter
  `otlphttp/otel_mcp` Traces per OTLP/HTTP an
  `host.containers.internal:4318`.
  Rest: `tls.insecure: true` zum Export nach `oteltui`
  und im PostgreSQL-Receiver zur `db`; Signale von
  `pg_otel`/`nginx` ohne Auth-Header können verworfen
  werden, wenn sie keinen gültigen Token senden.
- **`oteltui`:** Einsicht in Telemetrie. Nur `core_net`,
  TTY, kein Host-Port. Rest: Wer das TTY hat, sieht alles.
- **`rauthy` (IdP):** Identitätsdiebstahl und
  Rechteausweitung über die Vertrauenswurzel für `sub`,
  Rollen und Tokens. Nur intern im `auth_net` und, vom
  Browser aus, über die `nginx`-Allowlist unter
  `/auth/v1/` erreichbar (Admin-Pfade `403`); Passwörter nur in
  `local-secrets.conf`; die erlaubten OTP-Pfade
  (`otp_start`/`otp_finish`/`otp_resend`) sind für den
  Login nötig. Rest: Rauthy ist `0.38.3` und bleibt
  gepinnt; bei geleaktem `otp_resend`-Code droht eine
  Mail-Flut (kein Rate-Limit an `/auth/v1/`, kein Account-
  Takeover); bei neuem Rauthy-Volume ändert sich die
  `admin`-Sub und die Zuordnung herrenloser Alt-Einträge
  ist erneut zu prüfen.
- **`step-ca` (Dev-CA):** Gefälschte Leaf-Zertifikate
  (TLS-Bruch zu `nginx`/`rauthy`). CA-Schlüssel nur im
  CA-Volume, nie im Repository; Frontend/Backend und der
  Collector erhalten nur die öffentliche CA-Root;
  JWK-Provisioner ohne ACME, Erneuerung des `nginx`-
  Leafs im `webui`-Container. Rest: Renewal braucht die
  Provisioner-Credentials zur Laufzeit; läuft die
  Erneuerung nicht, laufen die Leaf-Zertifikate nach
  etwa 24 h ab.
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
  `oteltui`, `issuer-proxy`, `step-ca`, `rauthy`).
  Kein Signatur-Check – begründet (`TASK-24`,
  Mensch; F-37 in [findings.md](findings.md)):
  Das Digest-Pinning ist die durchgesetzte
  Integritätskontrolle; ein Signatur-Check
  setzte eine Signatur-Infrastruktur (Trust
  Root, `cosign`/policy-controller, Netz für
  Rekor) voraus, die dieses Referenzprojekt
  nicht betreibt. Das
  Restrisiko ist für den Referenzbetrieb
  benannt und akzeptiert.
- **Verlauf je Nutzer:** Fremde Einträge sehen, fremde
  `done`/`error` öffnen oder Existenz verraten. `user`
  sieht nur die neuesten 10 eigenen Einträge, `admin`
  die Union der neuesten 10 je Nutzer (höchstens 30);
  `GET /api/results/{id}` prüft serverseitig über
  `owner=sub` und Rolle – fremde `timeout`-Einträge sind
  auch für `admin` nie lesbar, jeder Fehlschlag ist
  einheitlich `404` ohne Existenz-Offenbarung; keine
  `users`-Tabelle, Rauthy führt Konten und Rollen.
  Rest: `admin`-Einträge bleiben ungetrimmt und können
  unbegrenzt wachsen; `owner_name` ist nur Anzeige und
  begründet kein Recht.

## Übergreifend

- **Spoofing intern:** Jede empfangende Komponente prüft
  Tokens selbst (`iss`, `exp`, eigene `aud`, `typ`
  `at+jwt`; ein `id_token` nie als Bearer); Service-Aufrufe
  nutzen `client_credentials` je Client, der Browser-Pfad
  den Token-Exchange mit erhaltenem `sub`. DB und Redis
  behalten ihre native Auth. Einzige unauthentifizierte
  Ausnahmen sind `/healthz` und `/api/health`. `nginx`
  prüft OTLP-Token nicht selbst, sondern reicht den Header
  an Frontend/Collector durch.
- **Denial of Service:** Begrenzt durch Nginx-Limits
  (API/OTLP), Worker-Semaphore, Stream-TTL und
  Collector-Limiter; an `/auth/v1/` gibt es kein
  `limit_req` in `nginx` (siehe `otp_resend` bei
  `rauthy` oben); ein Host-Angreifer auf Loopback ist
  außerhalb des Modells.
- **Manipulation:** DB-Constraints und Feldreihenfolge im
  Stream verhindern stille Abweichung von Ergebnis und
  Verlauf; Zeitstempel kommen von der Datenbank (`NOW()`);
  Eigentümer, Status und Sichtbarkeit folgen dem geprüften
  Token statt Client-Angaben (`owner=sub`, einheitlich
  `404` beim Einzelabruf).
- **Auskunft:** Logs und Telemetrie führen keine Secrets
  und keine unnötigen personenbezogenen Daten; `nginx`
  protokolliert Auth-Pfade ohne Query (keine Codes/Tokens),
  Tracing bleibt dort aus. Die Berechnung selbst liefert
  nur das Ergebnis; die persistierte Historie ist dagegen
  dem `sub` zugeordnet und nur nach den Regeln oben
  sichtbar – nicht mehr global für Mitnutzer.

Offene Punkte sind als Restgrenzen benannt, nicht
behoben, u. a.: DB-`cap_drop`-Ausnahme, internes
`tls.insecure` und Klartext-HTTP intern, unbegrenztes
Wachstum der `admin`-Historie, Leaf-Ablauf ohne
Erneuerung, fehlendes Rate-Limit an `/auth/v1/`,
Telemetrie-Auth von `pg_otel`/`nginx` sowie geänderte
`admin`-Sub nach Rauthy-Neuaufbau. Neue
Befunde werden im Task vor
dem Merge dokumentiert ([security.md](security.md#sicherheitsbefunde)).
