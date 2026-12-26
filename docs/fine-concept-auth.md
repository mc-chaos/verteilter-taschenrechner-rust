# Feinkonzept: Compose, IdP und TLS fuer M11

[README.md](../README.md) → [docs/index.md](index.md) →
**fine-concept-auth.md**

Dieses Feinkonzept konkretisiert
[ADR-002](adr-0002-auth-idp-tls.md),
[PDR-002](pdr-0002-auth-rollen-und-per-user-historie.md),
[design-auth.md](design-auth.md) und
[SPECS.md §15](SPECS.md#15-authentifizierung-rollen-und-per-user-historie-m11)
fuer die technische Umsetzung: Compose-Dienste, Umgebungs-
variablen, Rauthy- und `step-ca`-Provisionierung, `nginx`-
Routing, HTTP-Schnittstellen, Token-Pruefung, Datenbank-
Migrationen und Tests. Es beschreibt den Zielzustand fuer
`M11`, nicht den heutigen anonymen Ist-Zustand von
`podman-compose.yml` und `services/webui/nginx.conf`.

Was die Quellen nicht festlegen, ist als **offen** oder als
**Vorschlag** gekennzeichnet. Wo ein Name, ein Pfad oder eine
Version noetig waere, die aber keine Quelle nennt, wird nichts
stillschweigend ergaenzt (Abschnitt 13).

## 1. Geltung und Bezug

- **Milestone:** `M11` (AuthN/AuthZ, Rollen, per-User-Historie).
- **Task:** `TASK-33.7` (dieses Feinkonzept).
- **Entscheidungen:** [ADR-002](adr-0002-auth-idp-tls.md)
  mit Rauthy `0.38.3`, Issuer
  `https://localhost:8140/auth/v1/` und `step-ca`.
- **Fachliches Design:** [design-auth.md](design-auth.md)
  (`TASK-33.6`) mit Login-Ablauf, Rechte-Matrix,
  Fehler-Semantik und SQL-Skizzen.
- **Normative Spezifikation:**
  [SPECS.md](SPECS.md#15-authentifizierung-rollen-und-per-user-historie-m11)
  Abschnitt 15 (FR-01 bis FR-06) sowie Abschnitte 3, 5, 6, 8
  und 10 fuer HTTP-, Daten-, Container- und Testvertraege.
- **Ist-Stand (Ausgangspunkt):** sieben Dienste ohne
  Authentifizierung, `webui` auf Loopback-Port `8080`
  (Platzhalter `WEBUI_PORT`), `nginx` lauscht intern auf
  `8080`, Historie global, OTLP ohne Authentifizierung.

Geltungsbereich dieses Dokuments sind die Compose-Topologie,
die Konfiguration aller zehn Dienste, die Provisionierung von
Rauthy und `step-ca`, das `nginx`-Routing, die oeffentlichen
HTTP-Schnittstellen, die Token-Validierung, die
Datenbank-Migrationen und die Teststrategie zu `M11`.
Konkrete Client-IDs, Secret-Werte und unverifizierte
Rauthy-Details sind nicht festgelegt (Abschnitt 13).

**Port-Hinweis (TASK-91):** Der WebUI-Port wurde nach dem
M11-Feinkonzept von `8443` auf `8140` im bestätigten Block
`8140`–`8149` verschoben. TLS bleibt Pflicht; die folgenden
WebUI-Endpunkte und Listener-Angaben nennen den aktuellen Wert.

## 2. Compose-Aenderungen

Alle Aenderungen betreffen `podman-compose.yml` (Rolle
`warden` fuer Compose, `smith` fuer die Dienste und
`services/webui/`; dieses Dokument legt nur fest, was
geplant ist). Gepinnte Images, `cap_drop: [ALL]`,
schreibgeschuetztes Root-Dateisystem, `tmpfs` auf `/tmp` und
`no-new-privileges` bleiben der bestehende Haertungs-Stand
und werden fuer die neuen Dienste fortgeschrieben, soweit
es deren Einstiegspunkte zulassen.

### 2.1 Neuer Dienst `rauthy`

- Image: Rauthy `0.38.3`, per Tag gepinnt, kein `latest`
  (ADR-002 Entscheidung 1, PDR-002 D6).
- Daten: ein **eigenes Named Volume** fuer die
  Rauthy-Daten (Name ist Vorschlag, zum Beispiel
  `rauthy_data`); ohne dieses Volume aendert sich die
  `admin`-Sub beim Neuaufbau (Abschnitt 11.3).
- Erreichbarkeit: intern per HTTPS mit einem
  `step-ca`-Zertifikat (ADR-002 Entscheidung 2); die
  oeffentliche `pub_url`/Issuer ist
  `https://localhost:8140/auth/v1/` (Abschnitt 4.1).
- Kein eigener Host-Port; erreichbar nur ueber `nginx`
  (OIDC-Endpunkte und Login-UI) beziehungsweise intern.
- Healthcheck: kein Endpunkt ist in den Quellen benannt;
  ein Vorschlag ist ein HTTPS-Healthcheck gegen den
  Discovery- beziehungsweise JWKS-Endpunkt (**offen**,
  Abschnitt 13).

### 2.2 Neuer Dienst `step-ca`

- Eigener Container mit einem JWK-Provisioner **ohne
  ACME** (ADR-002 Entscheidung 7, PDR-002 D7).
- Daten: ein **eigenes CA-Volume** haelt CA-Schluessel und
  Provisionierungsdaten. Der CA-Schluessel ist gitignored
  beziehungsweise liegt nur im Volume, nie im Repository;
  die CA-Root ist oeffentlich (Abschnitt 5).
- Kein eigener Host-Port; die `step-ca` wird nur von
  `webui` (Ausstellung und Erneuerung des `nginx`-
  Zertifikats) und von `rauthy` (internes HTTPS-Zertifikat)
  angesprochen.
- Image-Version: in den Quellen nicht genannt (**offen**).

### 2.3 `webui` auf Port 8140

- Host-Bindung: Loopback `8140` statt `8080` (ADR-002
  Entscheidung 2, weil `cap_drop ALL` privilegierte Ports
  verbietet). Der Platzhalter `WEBUI_PORT` in
  `config/env-template` wird auf `8140` gestellt.
- `nginx` terminiert TLS auf `https://localhost:8140` und
  bleibt der einzige TLS-Terminator (Abschnitt 6).
- Zertifikats-Volume: `nginx` liest Serverzertifikat und
  -schluessel aus einem Volume (Name ist Vorschlag, zum
  Beispiel ein gemeinsames Leaf-Zertifikats-Volume mit
  `step-ca`, Abschnitt 5.3); das Root-Dateisystem bleibt
  schreibgeschuetzt.
- `step`-Binary: das `webui`-Image erhaelt das `step`-
  Werkzeug fuer die Erneuerung der Leaf-Zertifikate
  (Abschnitt 5.4).
- Renewal-Entrypoint: der Einstiegspunkt startet neben
  `nginx` den Erneuerungs-Daemon
  `step ca renew --daemon --exec "nginx -s reload"`
  (ADR-002 Entscheidung 7). Das genaue Entrypoint-
  Arrangement (Hauptprozess, Signal- und PID-Verhalten)
  ist eine Umsetzungsfrage und nicht in den Quellen
  festgelegt (**offen**).
- Interner Container-Port der TLS-Endstelle: `8140`; Compose
  veröffentlicht Host- und Container-Port `8140`. Port `8080`
  bleibt ausschließlich für den internen Scrape.

### 2.4 `frontend` und `backend`: neue Env-Variablen

Beide Dienste erhalten die in Abschnitt 3 und 8
beschriebenen Variablen fuer Issuer, JWKS, Audience,
Client-Zugangsdaten und Rollen-Claim. Das Frontend
(BFF) zusaetzlich fuer den Token-Exchange zum Backend
und fuer den `client_credentials`-Abruf zum Collector;
das Backend fuer seine eigene Audience und die
DB-/Redis-Rollen (Abschnitt 9.3). Konkrete Namen sind
Vorschlaege (Abschnitt 3); die Werte stehen nur in
`config/local-secrets.conf`.

### 2.5 `otel-collector` mit OIDC-Auth

- Die OTLP-Receiver (`grpc` `4317`, `http` `4318`) erhalten
  die OIDC-Authentifizierung aus Abschnitt 10; die
  PostgreSQL-, Redis- und `nginx`-Receiver bleiben
  unveraendert (Abschnitt 10.3 zu offenen Punkten).
- Issuer und JWKS des IdP sowie die Audience
  `otlp-collector` kommen aus der Umgebung (Abschnitt 3).
- Der Collector behaelt `core_net` und `metrics_net`
  (Abschnitt 2.8).

### 2.6 Einmaliger Migrationsdienst

- Ein eigener, **einmalig laufender** Dienst (Name ist
  Vorschlag, zum Beispiel `migrate`) fuehrt die
  versionierten SQL-Migrationen per `refinery` mit dem
  vorhandenen `tokio-postgres` aus und beendet sich
  danach (ADR-002 Entscheidung 8).
- Er nutzt die Migrator-Datenbankrolle mit DDL-Rechten
  (Abschnitt 11.2), keine Anwendungsrolle.
- `services/db/01-init.sh` schrumpft auf Erweiterungen
  (`pg_otel`) und die Monitor-Rolle; das Schema der
  Tabelle `calculations` kommt aus den Migrationen
  (Abschnitt 11.1).
- `scripts/stack-up.sh` exportiert vor dem Migrationslauf
  `PGOPTIONS="-c app.admin_sub=<sub>"`, sobald ein Admin-Sub bekannt ist
  (aus `ADMIN_SUB` oder ueber die Rauthy-Admin-API ermittelt); der Dienst
  `migrate` in `podman-compose.yml` reicht `${PGOPTIONS:-}` durch.
- Die V2-Migration liest `app.admin_sub` fuer den Backfill herrenloser
  Alt-Eintraege; ohne Wert und mit Alt-Eintraegen bricht sie mit einer
  eindeutigen deutschen Meldung ab (kein stiller Fallback). Auf einem
  leeren Volume ist der Wert nicht noetig.

### 2.7 `depends_on` und Healthchecks

- `webui`: wartet weiter auf gesundes `frontend`;
  zusaetzlich auf `step-ca` (Zertifikat) und `rauthy`
  (OIDC), sobald diese fuer den Start noetig sind.
- `frontend`: wie bisher auf `db`, `mq`, `backend`
  gesund und `otel-collector` gestartet; neu:
  `rauthy` fuer Login/JWKS.
- `backend`: wie bisher auf `db`, `mq` gesund und
  `otel-collector` gestartet; neu: `rauthy` (JWKS).
- `otel-collector`: wie bisher auf `db`, `mq` gesund
  und `oteltui` gestartet; neu: `rauthy` (JWKS).
- `migrate`: wartet auf gesundes `db`; kein
  Healthcheck, da einmalig.
- **Vorschlag** fuer `frontend`/`backend`: auf
  erfolgreichen Abschluss von `migrate` warten,
  damit keine Instanz vor den Migrationen schreibt.

Fuer `rauthy` ist ein Healthcheck gegen einen
OIDC-Endpunkt naheliegend; sein genauer Pfad ist gegen
Rauthy `0.38.3` zu verifizieren (**offen**). Fuer
`step-ca` ist kein Healthcheck in den Quellen genannt.
Der einmalige Migrationsdienst behaelt kein `restart:
unless-stopped`; er endet mit seinem Exit-Code.

### 2.8 Netzzugehoerigkeiten (Vorschlag)

Der Ist-Stand (`edge_net`: `webui` + `frontend`;
`core_net`: `frontend`, `backend`, `db`, `mq`,
`otel-collector`, `oteltui`; internes `metrics_net`:
`webui` + `otel-collector`) bleibt grundsaetzlich
bestehen. Die Zugehoerigkeit von `rauthy` und `step-ca`
legen die Quellen nicht fest (`design-auth.md`
Abschnitt 2). Noetig ist nur:

- `webui` muss `rauthy` erreichen (Proxy fuer Login-UI
  und OIDC-Endpunkte) und `step-ca` (Ausstellung und
  Erneuerung).
- `rauthy` muss von `frontend` (BFF, Token-Exchange,
  JWKS), `backend` (JWKS) und `otel-collector` (JWKS)
  erreichbar sein, weil jede Komponente Tokens selbst
  prueft.
- `rauthy` muss `step-ca` erreichen (internes
  HTTPS-Zertifikat).

**Vorschlag:** ein neues internes Netz `auth_net` nur
fuer `rauthy`, `step-ca`, `webui`, `frontend`, `backend`
und `otel-collector`, ohne Host-Port. Begruendung: So
bleibt `edge_net` (nur `webui` + `frontend`) unveraendert,
und `rauthy` muss nicht in `edge_net` und `core_net`
gehaengt werden. Ob dieses Netz so kommt oder die
Dienste in bestehende Netze haengen, ist **offen**
(Abschnitt 13); `edge_net` darf dabei nicht unbemerkt
seine Zwei-Dienste-Grenze verlieren.

## 3. Umgebungsvariablen

Versioniert wird nur `config/env-template` mit
Platzhaltern; die echten Werte stehen in
`config/local-secrets.conf` und werden zur Laufzeit
geladen (SPECS §6). Die Namen unten sind **Vorschlaege**,
soweit die Quellen keine
verbindlichen Namen nennen; sie sind vor der Umsetzung end-
gueltig festzulegen. In diesem Abschnitt stehen keine
Werte.

### 3.1 Neue Variablen in `config/env-template`

| Variable (Vorschlag) | Zweck |
|---|---|
| `WEBUI_PORT` (bestehend) | Host-Port der WebUI; neu `8140` |
| `OIDC_ISSUER` | Issuer `https://localhost:8140/auth/v1/` |
| `RAUTHY_PUB_URL` | oeffentliche Basis-URL von Rauthy |
| `RAUTHY_INTERNAL_URL` | interne HTTPS-URL fuer `nginx`/BFF |
| `OIDC_JWKS_URL` | JWKS-Endpunkt zur Schluesselpruefung |
| `OIDC_AUDIENCE_FRONTEND` | eigene Audience des Frontend |
| `OIDC_AUDIENCE_BACKEND` | Audience `backend` |
| `OIDC_AUDIENCE_COLLECTOR` | Audience `otlp-collector` |
| `OIDC_CLIENT_ID_BFF` | Browser-/BFF-Client (Abschnitt 4.2) |
| `OIDC_CLIENT_ID_BACKEND` | Client fuer Frontend → Backend |
| `OIDC_CLIENT_ID_OPERATOR` | Betriebsaufrufe |
| `OIDC_CLIENT_ID_COLLECTOR` | Client fuer Telemetrie |
| `STEP_CA_URL` | interne URL der `step-ca` |
| `STEP_CA_PROVISIONER` | Name des JWK-Provisioners |
| `DB_MIGRATOR_USER` | Datenbankrolle fuer Migrationen |
| `DB_FRONTEND_USER` | lesende Datenbankrolle |
| `DB_BACKEND_USER` | schreibende Datenbankrolle |

### 3.2 Secrets in `config/local-secrets.conf`

Nur Namen, keine Werte; die Datei bleibt gitignored:

| Variable (Vorschlag) | Zweck |
|---|---|
| `OIDC_CLIENT_SECRET_BFF` | Geheimnis des BFF-Clients |
| `OIDC_CLIENT_SECRET_BACKEND` | Geheimnis des Backend-Clients |
| `OIDC_CLIENT_SECRET_OPERATOR` | Geheimnis des Operator-Clients |
| `OIDC_CLIENT_SECRET_COLLECTOR` | Geheimnis des Collector-Clients |
| `RAUTHY_ADMIN_USER` | Bootstrap-Admin fuer die Admin-API |
| `RAUTHY_ADMIN_PASSWORD` | Passwort des Bootstrap-Admins |
| `RAUTHY_DB_PASSWORD` | (falls noetig) interne Zugangsdaten |
| `STEP_CA_PROVISIONER_PASSWORD` | Passwort des JWK-Provisioners |
| `STEP_CA_PASSWORD` | Passwortdatei/-schutz der CA |
| `DB_MIGRATOR_PASSWORD` | Passwort der Migrator-Rolle |
| `DB_FRONTEND_PASSWORD` | Passwort der lesenden Rolle |
| `DB_BACKEND_PASSWORD` | Passwort der schreibenden Rolle |

Die Nutzer-Passwoerter fuer `admin`, `user1` und
`user2` nennt keine Quelle; ob sie als Secrets, nur im
Bootstrap oder ueber die Admin-API gesetzt werden, ist
**offen**. Auch, ob `frontend` und `backend` getrennte
Datenbank- und Redis-Zugangsdaten erhalten oder die
bestehenden (`POSTGRES_*`, `REDIS_PASSWORD`,
`OTEL_MONITOR_*`) fortgeschrieben werden, entscheiden
die Umsetzungs-Tasks; fest steht nur die Rollentrennung
(Abschnitt 9.3).

## 4. Rauthy

### 4.1 `pub_url` und Issuer

- `pub_url` beziehungsweise Issuer ist
  `https://localhost:8140/auth/v1/` (ADR-002
  Entscheidung 2). Ueber diesen Issuer zeigen
  Discovery und JWKS fuer Browser, BFF, Backend und
  Collector.
- Rauthy wird intern per HTTPS mit einem `step-ca`-
  Zertifikat erreicht; `nginx` terminiert die externe
  TLS-Verbindung auf `8140` (Abschnitt 6).
- Version: Rauthy `0.38.3`, per Tag gepinnt
  (ADR-002 Entscheidung 1).

### 4.2 Clients

Vier Clients sind in den Quellen benannt; konkrete
Client-IDs und Scope-Namen ausser den Audiences
`backend` und `otlp-collector` sind nicht festgelegt
(**offen**). Jeder Client erhaelt die minimal noetigen
Scopes; die Namen dafuer sind gegen Rauthy `0.38.3` zu
verifizieren.

| Client | Zweck | Audience | Scopes |
|---|---|---|---|
| Browser/BFF | PKCE-Login, Callback im BFF | **offen** | minimal (**offen**) |
| Backend | Frontend → Backend | `backend` | minimal (**offen**) |
| Operator | Betriebsaufrufe | **offen** | minimal (**offen**) |
| Collector | Telemetrie | `otlp-collector` | minimal (**offen**) |

### 4.3 Rollen und Nutzer

- Rollen: `admin` und `user`; sie kommen aus dem Token
  (Abschnitt 8).
- Nutzer: `admin` mit Rolle `admin`; `user1` und
  `user2` mit Rolle `user` (PDR-002 D1).
- Konten und Rollen fuehrt allein Rauthy; eine
  `users`-Tabelle gibt es nicht (Abschnitt 11).

### 4.4 Idempotentes Bootstrap ueber die Admin-API

- `scripts/rauthy-bootstrap.sh` implementiert das idempotente
  Seeding ueber Rauthys Admin-API. Es legt die Rollen `admin` und
  `user`, die Nutzer `admin`, `user1` und `user2` sowie die OIDC-Clients
  Browser/BFF, Backend, Operator und Collector an.
- Rollen und Nutzer werden vor dem Anlegen per GET erkannt. OIDC-Clients
  werden per PUT auf die konfigurierte Form gebracht; Passwoerter werden
  idempotent gesetzt.
- `scripts/stack-up.sh --bootstrap` fuehrt das Skript nach der
  Rauthy-Bereitschaft ueber Compose aus. Ohne diese Option bleibt der
  Bootstrap ein separater Schritt; der normale Stack-Start aendert sich
  dadurch nicht.
- Zugangsdaten des Bootstrap-Admins und die
  Client-Secrets kommen ausschliesslich aus
  `config/local-secrets.conf` (Abschnitt 3.2); im
  Repository stehen nur Platzhalter.

## 5. `step-ca`

### 5.1 JWK-Provisioner ohne ACME

- Die Dev-CA `step-ca` laeuft als eigener Container mit
  einem **JWK-Provisioner ohne ACME** (ADR-002
  Entscheidung 7, PDR-002 D7).
- Leaf-Zertifikate leben etwa `24 h` und werden im
  `webui`-Container erneuert (Abschnitt 5.4).

### 5.2 Passwortdatei und CA-Volume

- Der Provisioner braucht Zugangsdaten; fuer den
  Renewal-Daemon werden Credentials des
  JWK-Provisioners benoetigt (ADR-002 Risiken). Ob sie
  als Passwortdatei im CA-Volume, als Umgebungsvariable
  oder als eingebundene Datei aus
  `config/local-secrets.conf` vorliegen, ist **offen**.
- Das CA-Volume haelt CA-Schluessel, Provisionierungs-
  daten und das daraus folgenden Material; es wird nicht
  versioniert. Die CA-Root ist oeffentlich, der CA-Key
  ist gitignored beziehungsweise nur im Volume
  vorhanden (ADR-002 Entscheidung 7).
- Wird der CA-Key versehentlich versioniert oder geht
  das Volume verloren, ist die gesamte lokale
  Vertrauenskette neu aufzubauen; das ist ein bekanntes
  Risiko (Abschnitt 13).

### 5.3 `nginx`-Serverzertifikat

- `nginx` nutzt ein von der `step-ca` ausgestelltes
  Leaf-Zertifikat fuer `https://localhost:8140`
  (Oeffentliche Origin, ADR-002 Entscheidung 2).
- Zertifikat und Schluessel liegen auf einem Volume,
  das `webui` (und zum Ausstellen `step-ca`) lesen
  kann; der CA-Schluessel selbst gehoert **nicht** in
  dieses Volume, sondern bleibt im CA-Volume
  (Abschnitt 5.2). Namen und Einhängepfade sind
  Vorschlaege der Umsetzung.
- Auch `rauthy` nutzt intern ein `step-ca`-Zertifikat
  fuer seine HTTPS-Erreichbarkeit (Abschnitt 4.1).

### 5.4 Truststore-Verteilung

- Die oeffentliche CA-Root wird in die Truststores der
  Komponenten verteilt, die interne TLS-Endpunkte
  ansprechen: mindestens `webui` (eigene Endstelle)
  und jeder Dienst, der `rauthy` oder `step-ca` intern
  per HTTPS erreicht.
- Die genaue Verteilung (Image-Schicht, Volume, bulk-
  Mount) ist eine Umsetzungsfrage und in den Quellen
  nicht festgelegt (**offen**). Vertrauenswurzel fuer
  Browser-Token bleibt Rauthy (Issuer/JWKS); die
  CA-Root sichert nur die Transport-Verschluesselung.

### 5.5 Renewal-Ablauf im `webui`-Container

1. Der `webui`-Entrypoint startet `nginx` mit dem
   aktuellen Leaf-Zertifikat.
2. Daneben laeuft
   `step ca renew --daemon --exec "nginx -s reload"`
   (ADR-002 Entscheidung 7, PDR-002 D7).
3. Der Daemon erneuert das Zertifikat vor Ablauf
   (Leaf-Lebensdauer etwa `24 h`) ueber die `step-ca`
   und laedt `nginx` danach neu.
4. Scheitert die Erneuerung, laufen die Zertifikate
   nach etwa `24 h` ab (PDR-002 Risiken); ein
   Alarm-/Healthcheck-Verhalten dafuer ist in den
   Quellen nicht festgelegt (**offen**).

Die benoetigten Provisioner-Credentials fuer den
Daemon sind der offene Punkt aus Abschnitt 5.2.

## 6. `nginx`

`nginx` bleibt TLS-Terminator und einziger Host-Port
(SPECS §6 und §8). Die bestehenden Regeln (Sicherheits-
header, `server_tokens off`, statische Assets,
Rate-Limits `30r/s` mit Burst `60`, `nodelay` und
Status `429`) bleiben bestehen und werden um die
Auth-Routen ergaenzt.

- `listen 8140 ssl` (extern): TLS-Terminierung auf
  `https://localhost:8140`; Host- und Container-Port
  sind `8140`.
- `/auth/v1/` (Vorschlag): Proxy an `rauthy` fuer
  Login-UI und OIDC-Endpunkte.
- Admin-Pfade von Rauthy: `403`, nicht proxyen.
- `/login/oauth2/code/rauthy`: an Frontend/BFF
  (Callback, ADR-002 Entscheidung 3).
- `/api/`: Proxy an `frontend:8000/api/`
  (bestehend).
- `/otel/v1/traces`, `/otel/v1/metrics`,
  `/otel/v1/logs`: nur `POST`, max. `256 KiB`,
  Rate-Limit; Proxy an das Frontend-Gateway
  (bestehend).
- `/otel/` (uebrig): `404`, kein Static-Fallback
  (bestehend).
- `/healthz`: direkt `200 ok`, ohne Access-Log und
  ohne Tracing (bestehend).

- Ueber `nginx` sind nur OIDC-Endpunkte und die
  Login-UI von Rauthy erreichbar; Admin-Pfade
  antworten mit `403` (ADR-002 Entscheidung 2).
  Die exakten Pfade der Login-UI und der
  OIDC-Endpunkte unter `/auth/v1/` sowie die
  Absetzung der Admin-Pfade sind gegen Rauthy
  `0.38.3` verifiziert (TASK-33.16; Tabelle in
  [security.md](security.md#idp-allowlist-von-nginx)).
- `/otlp/` im Sinne der Aufgabe entspricht den
  bestehenden exakten `/otel/v1/*`-Locations; eine
  Umbenennung auf `/otlp/` entscheiden die Quellen
  nicht. Der `Authorization`-Header wird bei OTLP
  **unveraendert** durchgereicht, damit Gateway
  beziehungsweise Collector downstream pruefen
  koennen (ADR-002 Entscheidung 6). Eine Token-
  Pruefung ist `nginx` nicht zugewiesen.
- Forwarded-Header (Vorschlag, noetig fuer Issuer-,
  Redirect- und Host-Erkennung hinter dem Terminator):
  `Host`, `X-Forwarded-For`, `X-Forwarded-Proto:
  https` und `X-Forwarded-Host` werden an `frontend`
  und `rauthy` gesetzt; `Authorization` bleibt bei
  `/api/` unveraendert nicht gesetzt, bei `/otel/`
  unveraendert durchgereicht. Die genaue Headerliste
  ist Umsetzungsdetail (**offen** im Detail).
- `/nginx_status` bleibt auf das `metrics_net`-Subnetz
  `172.30.77.0/24` beschraenkt (bestehend,
  `services/webui/nginx.conf`).

## 7. HTTP-Schnittstellen

Externe Basis ist `https://localhost:8140`. Fehler der
Frontend-API verwenden die JSON-Form `{"detail": "…"}`
mit Textmeldung (SPECS §3); `401` traegt zusaetzlich
die `WWW-Authenticate`-Challenge (Format **offen**,
Abschnitt 8.3). `/login/oauth2/code/rauthy` ist der
festgelegte Callback-Pfad des BFF; `/auth/login`
beziehungsweise `/auth/logout` als Einstiegspfade sind
Vorschlaege, weil die Quellen nur den Callback und das
RP-initiierte Logout nennen.

- `/auth/login` (Vorschlag), `GET`, ohne Auth:
  Weiterleitung zur IdP-Login-Seite.
- `/login/oauth2/code/rauthy`, `GET`, Code+PKCE:
  Session-Cookie und `302` (Vorschlag);
  Fehlstatus bei ungueltigem Code **offen**.
- `/auth/logout` (Vorschlag), `GET`/`POST`
  (**offen**), mit Session: RP-initiiertes Logout.
- `/api/calculate`, `POST`, mit gueltigem Token -> `200` mit
  Ergebnis; Fehler `401`, `422`, `502`, `503`, `504`.
- `/api/history`, `GET`, mit gueltigem Token, `200` mit
  `{"items":[…]}`; Fehler `401`, `503` ohne Reader.
- `/api/results/{id}`, `GET`, mit gueltigem Token -> `200`
  bei eigenem beziehungsweise als `admin` lesbarem
  Eintrag; sonst einheitlich `404`.
- `/api/health`, `GET`, **ohne Auth** (Ausnahme):
  `200`/`503` je nach DB und Redis.
- `/healthz`, `GET`, **ohne Auth** (Ausnahme):
  `200 ok`.
- `/otel/v1/traces`, `/otel/v1/metrics`,
  `/otel/v1/logs`, jeweils `POST`, mit
  Collector-Token -> Collector-Status wird
  uebernommen; Fehler `400`, `401` (Collector),
  `405`, `413`, `415`, `502`, `503`.

Zu den Statuscodes im Einzelnen (SPECS §3 und §15):

- `POST /api/calculate`: `422` bei Eingabevalidierung
  und Division durch Null sowie bei gRPC
  `INVALID_ARGUMENT`; `502` bei gRPC-Transport- oder
  Deadline-Fehler, Backend-Fehlerstatus
  oder nicht lesbarem Redis-Stream; `503`, wenn ein
  erforderlicher Dienst noch nicht gebunden ist;
  `504` ohne Stream-Ergebnis im Wartefenster, der
  Eintrag wird mit `timeout` persistiert und ist nur
  fuer den Einreichenden lesbar.
- `GET /api/history`: `user` sieht die neuesten 10
  eigenen Eintraege; `admin` die Union der neuesten
  10 je Nutzer, hoechstens 30 Zeilen; ohne gebundenen
  Reader `503` mit
  `{"detail":"Historien-Reader ist noch nicht bereit."}`.
- `GET /api/results/{id}`: eigener Eintrag immer
  lesbar; fremde `done`/`error` nur als `admin`;
  fremde `timeout` nie; jeder Fehlschlag einheitlich
  `404`, ohne die Existenz offenzulegen.
- OTLP: zulaessig sind `application/json` und
  `application/x-protobuf`; `413` ab `262144` Byte;
  `415` bei anderem Content-Type; `502`, wenn der
  Collector nicht erreichbar ist; `503`, wenn das
  Gateway nicht gebunden ist. Ein gueltiger
  Collector-Status wird unveraendert uebernommen.

Ohne Session sind weder Rechnen noch Historie
verfuegbar (SPECS §15, Akzeptanz zu FR-01).

## 8. Token und Validierung

### 8.1 Claims

Jede empfangende Komponente validiert selbst:
`iss`, `exp`, die eigene `aud` und `typ` `at+jwt`
(FR-02). Ein `id_token` wird nie als Bearer-Token
akzeptiert. Zusaetzlich traegt das Access-Token:

- `sub` — der autoritative Eigentuemer (`owner=sub`);
- Rollen (`admin`, `user`) — der Claim-Name ist in
  den Quellen nicht festgelegt und gegen Rauthy
  `0.38.3` zu verifizieren (**offen**);
- `exp` — Ablauf; abgelaufene Token werden abgelehnt.

### 8.2 Audience je Client

| Empfaenger | Erwartete Audience | Bezug |
|---|---|---|
| Frontend/BFF | nicht benannt (**offen**) | `design-auth.md` §3 |
| Backend | `backend` | ADR-002, `design-auth.md` §3 |
| Operator | nicht benannt (**offen**) | `design-auth.md` §3 |
| `otel-collector` | `otlp-collector` | ADR-002 Entscheidung 6 |

Tokens mit falschem `iss`, abgelaufener `exp`,
fremder `aud`, falschem `typ` oder als `id_token`
werden je Komponente abgelehnt (SPECS §15,
Akzeptanz zu FR-02/FR-03).

### 8.3 Middleware-Verhalten

- Die Pruefung erfolgt je Komponente in Middleware
  vor dem Handler; das Backend vertraut dem Frontend
  nicht und erzwingt `owner=sub` serverseitig
  (ADR-002 Entscheidung 4). Ein vom Client
  uebermittelter Eigentuemer wird nicht uebernommen.
- **401:** fehlende oder ungueltige Identitaet, mit
  `WWW-Authenticate`-Challenge; das konkrete
  Format der Challenge legen die Quellen nicht fest
  (**offen**).
- **403:** gueltige Identitaet ohne Recht, nur wo
  Offenbarung zulaessig ist, zum Beispiel die
  Rauthy-Admin-Pfade ueber `nginx` (Abschnitt 6).
  Beim Einzelabruf gilt abweichend immer `404`
  (Abschnitt 8.4).
- **404:** einheitlich bei `GET /api/results/{id}`,
  wenn der Eintrag nicht vorhanden, fremd oder ein
  fremder `timeout` ist (Abschnitt 7).
- Telemetrie: ungueltiger Token am Collector `401`
  und still verworfen; die Berechnung laeuft weiter
  (Abschnitt 10).

### 8.4 Rechte-Matrix (Kurzform)

| Aktion | `user` | `admin` | ohne Identitaet |
|---|---|---|---|
| Rechnen | ja | ja | `401` |
| Eigene Historie | ja, max. 10 | ja, max. 10 eigene | `401` |
| Fremde Historie | nein | ja, Union max. 30 | `401` |
| Fremden `done`/`error` oeffnen | `404` | ja | `401` |
| Fremden `timeout` oeffnen | `404` | `404` | `401` |

Die vollstaendige Matrix steht in `design-auth.md`
Abschnitt 8.

## 9. Service-zu-Service

### 9.1 `client_credentials`

Service-zu-Service-Aufrufe nutzen `client_credentials`
je Workload-Client mit eigener Audience und minimalem
Scope (ADR-002 Entscheidung 5, FR-03). Betroffen sind
der Backend-Client (Frontend → Backend, Audience
`backend`) und der Collector-Client (Telemetrie,
Audience `otlp-collector`); Operator- und BFF-Client
siehe Abschnitt 4.2.

### 9.2 Token-Exchange am Frontend

- Das Frontend tauscht den User-Token per
  Token-Exchange aus; `sub` bleibt erhalten, die
  Audience ist das Backend (ADR-002 Entscheidung 4,
  `design-auth.md` Abschnitt 5).
- Das Backend prueft das Token gegen seine eigene
  Audience und setzt `owner` serverseitig auf `sub`.
- Fuer Service-zu-Service-Aufrufe steht der
  Backend-Client mit `client_credentials` bereit;
  die genaue Kombination beider Verfahren auf einem
  Aufruf ist **offen** (`design-auth.md` Abschnitt 5).

### 9.3 Datenbank- und Redis-Rollen

Datenbank und Redis behalten ihre native Auth mit
getrennten Rollen; diese Rollen sind keine
OIDC-Clients (ADR-002 Entscheidung 5):

- **Frontend** liest (Historie, Einzelabruf).
- **Backend** schreibt und haelt die Retention.
- **Migrator** fuehrt die DDL der Migrationen aus.
- **OTel-Monitor** liest nur, mit `pg_monitor`
  (bestehende Rolle aus `01-init.sh`).

Fuer Redis ist nur die native Auth mit Passwort belegt
(bestehender Ist-Stand); eine getrennte Rollen- oder
ACL-Aufteilung je Dienst ist in den Quellen nicht
festgelegt (**offen**). Passwort-Namen siehe
Abschnitt 3.2.

## 10. Collector-OIDC

### 10.1 Konfigurationsskizze

Der Collector authentifiziert per OIDC gegen das
IdP-JWKS (ADR-002 Entscheidung 6). Die folgende Skizze
ist schematisch; Name, Version und genaue Syntax der
Auth-Extension fuer Collector Contrib `0.114.0` sind
**offen** und zu verifizieren (Abschnitt 13):

```yaml
# Schema (Namen offen, Abschnitt 13)
extensions:
  <oidc-extension>:
    issuer: https://localhost:8140/auth/v1/
    audience: otlp-collector

receivers:
  otlp:
    protocols:
      http:
        auth:
          authenticator: <oidc-extension>
      grpc:
        auth:
          authenticator: <oidc-extension>
```

Geprueft werden `iss`, `exp`, `typ` `at+jwt` und die
Audience `otlp-collector` gegen das IdP-JWKS.

### 10.2 Verhalten

- Ein `id_token` wird abgelehnt; ein ungueltiger
  Token fuehrt zu `401` und wird still verworfen.
- Telemetrie **ohne** Token wird ebenfalls still
  verworfen; die Berechnung laeuft weiter (FR-04).
- Frontend und Backend senden ihre Telemetrie mit
  `client_credentials` beziehungsweise einem
  gueltigen Token fuer `otlp-collector`; die
  Browser-Telemetrie traegt kein Access-Token fuer
  den Collector und wird verworfen (`design-auth.md`
  Abschnitt 7).
- `nginx` reicht den `Authorization`-Header
  unveraendert durch und prueft selbst keine Token
  (Abschnitt 6).

### 10.3 Offene Punkte

- **Extension und Version:** Der genaue Name und die
  verfuegbare Version der OIDC-Auth-Extension im
  gepinnten Collector `0.114.0` sind zu pruefen;
  die Skizze oben nennt sie bewusst nicht.
- **`pg_otel`-Telemetrie:** Ob `pg_otel` Auth-Header
  senden kann, ist offen; ihre Signale wuerden sonst
  still verworfen.
- **`nginx`-Telemetrie:** Gleiches gilt fuer die
  `nginx`-OTel-Signale beziehungsweise den
  `stub_status`-Scrape ueber `metrics_net`, der
  bisher ohne Auth laeuft.

## 11. Datenbank

### 11.1 Migrationen und Reihenfolge

Schemaaenderungen laufen ueber versionierte
SQL-Migrationen (`refinery` mit dem vorhandenen
`tokio-postgres`) in einem eigenen Migrationsschritt
(Abschnitt 2.6). `services/db/01-init.sh` schrumpft auf
die Extension `pg_otel` und die Monitor-Rolle. Die
Dateinamen sind Vorschlaege; die Reihenfolge folgt den
Abhaengigkeiten:

1. `owner_sub`, `owner_name` und `status` an
   `calculations` ergaenzen (Typen und `NOT NULL`
   sind Teil der Migration; die Quellen nennen sie
   nicht).
2. Herrenlose Alt-Eintraege dem Nutzer `admin`
   zuordnen (Abschnitt 11.3).
3. Index `(owner_sub, created_at DESC, id DESC)`
   anlegen beziehungsweise bestaetigen (SPECS §5
   fuehrt ihn bereits im Soll-Schema).

Ob die Zuordnung (2) eine eigene Migration wird oder
Teil von (1), entscheiden die Umsetzungs-Tasks; fest
steht nur: Nichts wird geloescht oder verborgen.

### 11.2 Rollen

Siehe Abschnitt 9.3: Frontend liest, Backend schreibt
und haelt die Retention, Migrator fuehrt die DDL aus,
OTel-Monitor liest nur mit `pg_monitor`. Die
bestehende Monitor-Rolle aus `01-init.sh` bleibt
erhalten; die uebrigen Rollen entstehen ueber die
Migrationen beziehungsweise die Init-Rolle.

### 11.3 Anzeige, Retention und Alt-Daten

`calculations.owner_sub` ist der autoritative
Subjekt-Claim, `owner_name` dient nur der Anzeige,
`status` ist `done`, `error` oder `timeout`
(ADR-002 Entscheidung 8). Eine `users`-Tabelle gibt es
nicht; Rauthy ist die Quelle der Wahrheit.

Anzeige-SQL (`$owner_sub` aus dem Token, nie vom
Client):

```sql
-- Rolle user: neueste 10 eigene
SELECT * FROM calculations
WHERE owner_sub = $owner_sub
ORDER BY created_at DESC, id DESC
LIMIT 10;
```

```sql
-- Rolle admin: Union der neuesten 10 je Nutzer,
-- hoechstens 30 Zeilen (nur Anzeige)
SELECT id, owner_sub, owner_name, status,
       created_at
FROM (
  SELECT *,
         ROW_NUMBER() OVER (
           PARTITION BY owner_sub
           ORDER BY created_at DESC, id DESC
         ) AS rn
  FROM calculations
) AS ranked
WHERE rn <= 10
ORDER BY created_at DESC, id DESC
LIMIT 30;
```

Retention: Es gelten nur die neuesten 10, nur fuer die
Rolle `user`, im Backend-Insert mit Advisory-Lock;
`admin` bleibt ungetrimmt (ADR-002 Entscheidung 9).
Die Rolle steht nicht in `calculations`; der
Aufrufer muss sie aus dem Token kennen. Wie ein
Cleanup-Job ohne `sub` Eigentuemer und Rolle ermittelt
und welcher Schluessel fuer den Advisory-Lock je
`owner_sub` gilt, bleibt **offen** (`design-auth.md`
Abschnitte 10 und 12; SPECS §13).

Alt-Daten: Herrenlose Eintraege ohne Eigentuemer
werden dem Nutzer `admin` zugeordnet; danach gelten
Anzeige- und Retention-Regeln. Aendert sich die
`admin`-Sub bei einem neuen Rauthy-Volume, muss die
Zuordnung erneut geprueft werden (ADR-002 Risiken).

## 12. Teststrategie

Aufgeteilt nach Ebene; die verbindlichen Vertrags-
details stehen in SPECS Abschnitt 10 und in
`docs/testing.md`.

- **Rust-Unit:** Token-Pruefung (`iss`, `exp`,
  `aud`, `typ`, `id_token`-Ablehnung), Rollen- und
  `owner=sub`-Durchsetzung, SQL der Anzeige- und
  Retention-Algorithmen gegen Testdaten.
- **Rust-Integration:** REST → gRPC → Worker → DB vor
  Stream mit Auth; per-User-Top-10-Sortierung und
  Admin-Union; Einzelabruf `404`-Semantik fuer fremde
  und `timeout`-Eintraege; OTLP-Gateway mit und ohne
  Token.
- **Bats (Shell):** Pruefung von Doctor- und
  Hook-Verhalten (bestehend); zusaetzlich naheliegend:
  Vollstaendigkeit von `config/env-template` ohne
  Secret-Werte, Compose-Dienste und Healthchecks,
  Abwesenheit von Secrets im Repository.
- **Playwright-E2E:** vollstaendiger Stack ueber
  `https://localhost:8140` mit Browser-Login ueber
  die IdP-Seite (`scripts/run-e2e.sh`); API-Tests mit
  Token fuer Rechnen, Historie und Einzelabruf je
  Rolle (PDR-002 D8); mehr als zehn Berechnungen je
  Nutzer und exakte Anzeige der neuesten zehn (SPECS
  §10). Der Collector muss angenommene Signale
  melden, keine fehlgeschlagenen Spans durch
  gueltige Produzenten.
- **Manuelle Abnahme:** die Akzeptanzliste zu FR-01
  bis FR-06 (SPECS §15): falsche `iss`/`exp`/`aud`/
  `typ`-Token und `id_token` werden je Komponente
  abgelehnt; `user` sieht nur die eigenen zehn;
  `admin` hoechstens 30 Zeilen; fremde `timeout` nie
  lesbar; Telemetrie ohne Token still verworfen;
  extern nur `8140`, `/healthz` und `/api/health`
  ohne Anmeldung.

## 13. Offene Punkte und Risiken

Offen (vor oder waehrend der Umsetzung zu klaeren):

- **Rauthy-Details:** exakte Endpunkte fuer
  Login-UI, OIDC, JWKS und Admin-API; Claim-Name der
  Rollen; konkrete Client-IDs und Scope-Namen; das
  reproduzierbare, idempotente Seeding ueber die
  Admin-API (Abschnitte 4 und 6).
- **Audiences:** Browser-/BFF- und Operator-Audience
  sind nicht benannt (Abschnitt 8.2).
- **`step-ca`-Erneuerung:** Provisioner-Credentials
  fuer den Renewal-Daemon, Ort und Format der
  Passwortdatei, Image-Version der `step-ca` und
  des `step`-Werkzeugs, Entrypoint-Anordnung im
  `webui`-Container (Abschnitte 2.2, 2.3, 5.2, 5.5).
- **Collector:** Name und Version der
  OIDC-Auth-Extension im gepinnten Collector
  `0.114.0`; exakte Konfigurationssyntax
  (Abschnitt 10.1).
- **Telemetrie ohne Header-Faehigkeit:** `pg_otel`-
  und `nginx`-Signale koennen moeglicherweise keine
  Auth-Header senden und wuerden still verworfen
  (Abschnitt 10.3).
- **Retention ohne Token** -> Wie ein Cleanup-Job ohne
  `sub` Eigentuemer und Rolle ermittelt, und die
  Schluesselwahl des Advisory-Locks je `owner_sub`
  (Abschnitt 11.3).
- **Session-Details:** Verwahrung des Refresh-Tokens
  ueber den `localStorage`-Ausschluss hinaus; Format
  der `WWW-Authenticate`-Challenge; Kombination von
  Token-Exchange und Backend-`client_credentials`
  auf einem Aufruf (Abschnitte 7, 8.3, 9.2).
- **Topologie-Details:** Netzzugehoerigkeit von
  `rauthy` und `step-ca` (Vorschlag `auth_net`,
  Abschnitt 2.8); interner TLS-Port im `webui`-
  Container; interne HTTPS-Hostnamen und der Weg
  zum JWKS unter dem oeffentlichen Issuer;
  Healthcheck-Pfade fuer `rauthy` und `step-ca`;
  Verteilung der CA-Root (Truststore).

Risiken (aus ADR-002, PDR-002 und `design-auth.md`):

- Rauthy ist eine `0.x`-Version und muss gepinnt
  bleiben; das reproduzierbare Seeding muss Nutzer,
  Rollen und Clients zuverlaessig anlegen.
- Laeuft die Zertifikats-Erneuerung nicht, laufen
  die Leaf-Zertifikate nach etwa `24 h` ab.
- Eintraege von `admin` werden nicht getrimmt und
  koennen unbegrenzt wachsen.
- Die `admin`-Sub aendert sich bei einem neuen
  Rauthy-Volume; Alt-Daten-Zuordnung dann erneut
  pruefen.
- Falsche Rollenzuordnung oder falsche
  `404`-Antworten wuerden Sichtregeln aushebeln
  beziehungsweise die Existenz fremder Eintraege
  offenbaren; beides muss serverseitig und
  einheitlich durchgesetzt sein.
- Interne Strecken bleiben Klartext-HTTP; dieses
  Restrisiko ist benannt, nicht behoben.
