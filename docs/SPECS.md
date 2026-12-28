# Verbindliche Spezifikation — Verteilter Taschenrechner (Rust)

[README.md](../README.md) → [docs/index.md](index.md) → **SPECS.md**

Diese Spezifikation überträgt das freigegebene Design des Referenzprojekts
Verteilter-Taschenrechner-Python in die verbindlichen Verträge dieses
Rust-Projekts. Fachlich wird ein verteilter Taschenrechner für authentifizierte
Nutzer (Rollen `admin` und `user`, Abschnitt 15) mit getrennten Containern
für WebUI, Frontend, Backend, Datenbank und Nachrichtenvermittlung
entwickelt. Durchgängige OpenTelemetry-Signale machen
die Abläufe bis in die Infrastruktur beobachtbar.

## 1. Zweck, Umfang und Ziele

Das Projekt ist ein praxisnahes Referenz- und Testprojekt für
Multi-Agent-Orchestrierung, Spec-Driven Development, isolierte Git-Worktrees
und TDD. Fachlich wird ein verteilter Taschenrechner für authentifizierte
Nutzer (Rollen `admin` und `user`, Abschnitt 15) mit getrennten Containern
für WebUI, Frontend, Backend, Datenbank und Nachrichtenvermittlung
entwickelt. Durchgängige OpenTelemetry-Signale machen
die Abläufe bis in die Infrastruktur beobachtbar.

 Ziele:

- Alle Dateien, Caches, temporären Daten und Worktrees bleiben unter der
  Git-Wurzel. Kein Projektablauf verwendet System-Temp oder Verzeichnisse
  außerhalb des Projektbaums.
- Die Anwendungs- und Observability-Komponenten sind einzeln containerisiert
  und über `podman-compose` startbar.
- Nur die WebUI exponiert einen Host-Port, gebunden an Loopback. `edge_net`
  enthält ausschließlich WebUI und Frontend; Backend, Datenbank, Redis,
  Collector und `otel-tui` sind nicht vom Host erreichbar.
- Die WebUI zeigt Eingabe und aktuelles Ergebnis oben sowie je nach Rolle
  die neuesten eigenen respective — für `admin` — die neuesten
  Einträge je Nutzer mit Zeitstempel unten (Abschnitt 15).
- Der Rechenpfad ist asynchron: REST/JSON zum Frontend, gRPC zum Backend,
  PostgreSQL-Commit vor Redis-Stream und Ergebnisabholung durch das Frontend.
- Ein korrelierter Trace verknüpft Browser, Nginx, Frontend, gRPC-Aufruf,
  Backend, Datenbank und Redis-Verarbeitung.
- Dokumentation, Hooks, Tests, lokale Umgebung und Aufgabenverwaltung bleiben
  reproduzierbar und im lokalen Repository-Workflow prüfbar.

 Nicht-Ziele:

- Freitext-Formeln, Klammern oder Operator-Präzedenz. Eine Anfrage enthält
  genau zwei Operanden und einen Operator aus `+`, `-`, `*`, `/`.
- Cloud- oder Kubernetes-Deployment. Der GitHub-Actions-Workflow
  (`.github/workflows/ci.yml`) spiegelt die verbindlichen
  lokalen Prüfungen auf GitHub (Remote `upstream`), läuft
  bei Push und Pull Request und ersetzt die lokalen Gates
  nicht (siehe [quality.md](quality.md#github-ci)).

## 2. Zahlenvertrag und Zeitstempel

### Operanden und Validierung

- Operanden sind endliche Dezimalzahlen im inklusiven Bereich
  `[-1e12, 1e12]`.
- Höchstens zehn Nachkommastellen sind zulässig.
- `NaN`, `Inf`/`Infinity`, boolesche Werte, nicht numerische Werte,
  ungültige Operatoren, Bereichsüberschreitungen und mehr als zehn
  Nachkommastellen werden abgelehnt.
- REST akzeptiert Dezimalwerte als Zahl oder numerischen String; der
  gRPC-Vertrag überträgt Operanden als Strings. Die WebUI normalisiert ein
  Komma zu einem Punkt. Andere Formate werden nicht angenommen.
- Division durch positive oder negative Null wird abgelehnt. `0` ist als
  Operand sonst erlaubt, auch als erster Divisionsoperand.
- Abgewiesene Eingaben erzeugen keinen Datenbankeintrag.

Verifizierte Fehlermeldungen aus der gemeinsamen fachlichen Validierung:

| Bedingung | Meldung |
|---|---|
| boolescher Operand | `Boolesche Werte sind als Operanden nicht erlaubt.` |
| Nicht numerischer String | `Der Operand ist keine gültige Dezimalzahl.` |
| anderer inkompatibler Eingabetyp | `Der Operand muss eine Zahl oder ein numerischer String sein.` |
| nicht endlicher Wert | `Nur endliche Dezimalzahlen sind erlaubt (kein NaN oder Infinity).` |
| mehr als zehn Nachkommastellen | `Maximal 10 Nachkommastellen sind erlaubt.` |
| Betrag größer als `1e12` | `Der Betrag darf 1e12 nicht überschreiten.` |
| Division durch Null | `Null ist als Divisor nicht erlaubt.` |

Die Fehlerantwort für eine fehlerhafte JSON-Struktur oder einen fehlenden
REST-Wert ist ein JSON-Objekt mit Feld `detail` (Textmeldung) und Status
`422`; der Frontend-Handler (axum, `services/frontend/src/api.rs`)
normalisiert ungültiges JSON, Nicht-Objekte und fehlende Pflichtfelder auf
diese Meldungen.

### Rechnung und Ausgabe

- Gerechnet wird dezimal, nicht mit binärer Gleitkomma-Arithmetik.
- Interne Rechenpräzision: 60 signifikante Stellen.
- Ergebnisse werden auf zehn Nachkommastellen mit `ROUND_HALF_UP`
  quantisiert.
- Die Darstellung ist Festkomma ohne wissenschaftliche Notation und ohne
  überflüssige Endnullen. Beispiele: `"100"`, `"0.3"`, `"-12.5"`.
- Negative Null wird als `"0"` normalisiert.
- REST-Antwort und gespeicherter Verlauf liefern für dieselbe
  `calculation_id` bitidentische Operand-, Ergebnis- und Zeitstempelstrings.

### Zeitstempel

PostgreSQL erzeugt `created_at` als `TIMESTAMPTZ NOT NULL DEFAULT NOW()`.
Dieser Wert ist die einzige Zeitstempelquelle. API und Stream geben ihn als
UTC-ISO-8601 mit `Z`-Suffix aus, beispielsweise
`2026-12-06T12:00:00Z`. Die lokale UI formatiert den Zeitstempel für die
Anzeige mit deutscher Locale (`de-DE`, kurzes Datum, mittlere Uhrzeit).

## 3. HTTP-Verträge

Die JSON-Feldreihenfolge ist verbindlich, weil sie Teil des übertragenen
Vertrags ist. HTTP-Fehler verwenden das JSON-Objekt `{"detail": "…"}`
mit Textmeldung — auch die Eingabevalidierung liefert keinen strukturierten
`detail`-Wert, sondern eine Textmeldung (siehe Abschnitt 2).

### `POST /api/calculate`

Request: `application/json`, Felder in dieser Reihenfolge:

| Feld | Typ | Bedeutung |
|---|---|---|
| `operand_a` | Dezimalzahl oder Dezimalstring | erster Operand |
| `operator` | String | einer von `+`, `-`, `*`, `/` |
| `operand_b` | Dezimalzahl oder Dezimalstring | zweiter Operand |

Erfolg: `200 OK`, Felder in dieser Reihenfolge:

| Feld | Typ | Bedeutung |
|---|---|---|
| `calculation_id` | UUID-String | vom Frontend vergebene UUIDv4 |
| `operand_a` | String | normalisierter Festkommaoperand |
| `operator` | String | Rechenoperator |
| `operand_b` | String | normalisierter Festkommaoperand |
| `result` | String | quantisiertes Festkommaergebnis |
| `created_at` | String | UTC-ISO-8601 mit `Z` |

Fehlerstatus und verifizierte Antworttexte:

| Status | Bedingung | `detail` |
|---|---|---|
| `422` | Eingabevalidierung, einschließlich Division durch Null | Validierungsdetails; Division durch Null: `Null ist als Divisor nicht erlaubt.` |
| `422` | gRPC `INVALID_ARGUMENT` (Validierungs- oder Strukturfehler) | `Das Backend hat die Berechnung abgelehnt: {Text}` |
| `502` | Backend gRPC `UNAVAILABLE` oder `RESOURCE_EXHAUSTED`, gRPC-Transport- oder Deadline-Fehler | `Der SOAP-Aufruf an das Backend ist fehlgeschlagen: {Fehlertext}` |
| `502` | Backend publiziert `status=error` | `Die Backend-Berechnung ist fehlgeschlagen: Berechnung fehlgeschlagen` |
| `502` | Redis-Stream nicht lesbar | `Der Redis-Stream ist nicht erreichbar: Der Redis-Stream konnte nicht gelesen werden.` |
| `504` | Kein Stream-Ergebnis innerhalb des Wartefensters | `Beim Warten auf das Berechnungsergebnis ist eine Zeitüberschreitung aufgetreten.` |
| `503` | erforderlicher Dienst im Frontend nicht gebunden | `{Dienstname} ist noch nicht bereit.` |

Ein Timeout-Eintrag wird mit Status `timeout` persistiert
(Abschnitt 5); er ist nur für den einreichenden Nutzer lesbar
(Abschnitt 15, FR-06).

### `GET /api/history`

Erfolg: `200 OK`, JSON-Objekt mit genau dem Feld `items`. Ein Nutzer mit
Rolle `user` sieht die neuesten 10 eigenen Einträge, neueste zuerst, nach
`created_at DESC, id DESC` sortiert. Ein Nutzer mit Rolle `admin` sieht die
Vereinigung der neuesten 10 Einträge je Nutzer, höchstens 30 Zeilen; diese
Begrenzung gilt nur für die Anzeige, nicht für die Retention. Jeder Eintrag
verwendet dieselbe Feldreihenfolge wie die Erfolgsantwort von
`POST /api/calculate`. Die Daten kommen direkt aus PostgreSQL.
Bei Datenbankfehlern antwortet der Endpunkt mit `503` und
`{"detail":"Der Verlauf ist derzeit nicht verfügbar."}` (Präzisiert gemäß
Befund B-002 aus TASK-57.2.1).

Wenn der Reader nicht gebunden ist, antwortet der Endpunkt mit `503` und
`{"detail":"Historien-Reader ist noch nicht bereit."}`.

### `GET /api/results/{id}`

Eigener Eintrag ist für den einreichenden Nutzer immer lesbar. Fremde
Einträge mit Status `done` oder `error` sind nur für Nutzer mit Rolle
`admin` lesbar; fremde Einträge mit Status `timeout` sind nie lesbar, auch
nicht für `admin`. Jeder Fehlschlag antwortet einheitlich mit `404` und
offenbart die Existenz des Eintrags nicht (Abschnitt 15, FR-06). Ausnahme:
Ist der Historien-Reader nicht gebunden oder die Datenbank nicht erreichbar,
antwortet der Endpunkt mit `503` und den jeweiligen `detail`-Texten
(`Historien-Reader ist noch nicht bereit.` beziehungsweise
`Der Einzelabruf ist derzeit nicht verfügbar.`); die einheitliche `404`
bleibt für Zugriffs- und Existenzfehlschläge verbindlich (Präzisiert gemäß
Befund B-001 aus TASK-57.2.1).

### `GET /api/health`

Readiness prüft Datenbank, Redis und Collector parallel. JSON-Felder in
Reihenfolge:

1. `status`: `"ok"` oder `"degraded"`.
2. `db`: `"ok"` oder `"down"`.
3. `mq`: `"ok"` oder `"down"`.
4. `collector_healthy`: boolesch.
5. `accepted_spans`: Ganzzahl.
6. `failed_spans`: Ganzzahl.
7. `accepted_metric_points`: Ganzzahl.
8. `accepted_log_records`: Ganzzahl.

HTTP-Status ist `200` genau dann, wenn Datenbank und Redis erreichbar sind,
sonst `503`. Der Collector-Zustand bleibt separat und ändert diesen
Readiness-Status nicht.

### Prozess-Liveness

`GET /healthz` auf Frontend und Backend antwortet mit `200 OK` und
`{"status":"ok"}`. Es prüft keine Abhängigkeiten.

### OTLP-Gateway

Das Frontend bietet `POST /otel/v1/traces`,
`POST /otel/v1/metrics` und `POST /otel/v1/logs` an. Zulässige
Content-Types sind `application/json` und `application/x-protobuf`; Parameter
wie `charset` werden toleriert. Der unveränderte Body, Content-Type und
Authorization-Header werden an den entsprechenden Collector-Endpunkt
weitergereicht; der Collector-Status wird übernommen. Die Pfade verlangen
eine Session: Anonyme Anfragen antworten `401` mit Bearer-Challenge, bevor
der Handler läuft. Die OTLP-Receiver des Collectors authentifizieren ihre
Produzenten per OIDC (Audience `otlp-collector`, Abschnitt 15, FR-04) und
verwerfen ungültige Telemetrie, während die Berechnung weiterläuft. Nginx
prüft das Token nicht selbst (Präzisiert gemäß Befund B-003 aus
TASK-57.2.1).

| Status | Bedingung | `detail` |
|---|---|---|
| Upstream-Status | Collector erreichbar | Antwortstatus des Collectors |
| `400` | ungültiger `Content-Length` | `Der Content-Length-Header ist ungültig.` |
| `405` | Methode ungleich POST | Framework-Methodenfehler |
| `413` | Payload größer als 262144 Byte | `OTLP-Payload überschreitet das Limit von 262144 Bytes.` |
| `415` | anderer Content-Type | `Nur application/json oder application/x-protobuf werden unterstützt.` |
| `502` | Collector nicht erreichbar | `Der OTel-Collector ist nicht erreichbar: {Fehlertext}` |
| `503` | Gateway nicht gebunden | `OTel-Gateway ist noch nicht bereit.` |

## 4. gRPC-Vertrag

Der normative Backend-Vertrag verwendet Protocol Buffers in proto3. Der
Frontend-Client verwendet diesen gRPC-Vertrag für Berechnungsaufträge. Das
Backend stellt zusätzlich weiterhin seinen SOAP-1.1-Endpunkt mit WSDL bereit;
das Frontend ruft ihn nicht auf.

### Transport und Protobuf-Schema

- Schema-Datei: `proto/calculator.proto`; Paket: `calculator.v1`.
- Dienst: `CalculatorService`.
- Transport: gRPC über HTTP/2 mit h2c (Klartext) auf Port `50051` in den
  Backend-Container-Netzen; der Port wird nicht an den Host gebunden.
- Standard-Bind-Adresse: `0.0.0.0:50051`; der Schlüssel `grpc_bind_addr`
  überschreibt den Wert. Die HTTP-Bind-Adresse `bind_addr` bleibt bei
  `0.0.0.0:8001`.
- Das Frontend verwendet standardmäßig `http://backend:50051`. Sein
  Konfigurationsschlüssel heißt `backend_grpc_url`; der aktuelle
  `Config::from_env`-Code liest genau diesen kleingeschriebenen
  Umgebungsvariablennamen. Die Compose-Datei setzt dagegen
  `BACKEND_GRPC_URL` in Großbuchstaben; dieser Eintrag wird vom Frontend-Code
  derzeit nicht gelesen, sodass in Compose der Standardwert greift. Die
  Umgebungsvariablen-Schreibweise ist damit zwischen Compose und Frontend
  inkonsistent.
- `GET /healthz` bleibt ein HTTP-Endpunkt auf Port `8001`.
- TLS für interne Strecken ist eine separate offene Entscheidung.
- Die maximale Größe einer gRPC-Nachricht beträgt 64 KiB.

```proto
syntax = "proto3";

package calculator.v1;

service CalculatorService {
  rpc SubmitCalculation(SubmitCalculationRequest)
      returns (SubmitCalculationResponse);
}

message SubmitCalculationRequest {
  string calculation_id = 1;
  string operand_a = 2;
  string operator = 3;
  string operand_b = 4;
}

message SubmitCalculationResponse {
  string calculation_id = 1;
  string status = 2;
}
```

`SubmitCalculation` ist ein unärer RPC-Aufruf. Die Anfrage enthält die
Berechnungs-ID, beide Operanden als Dezimalstrings und den Operator.
`calculation_id` muss eine gültige UUID sein; andernfalls weist der Backend-
gRPC-Dienst die Anfrage vor der Worker-Einreihung mit `INVALID_ARGUMENT` und
`calculation_id ist keine gültige UUID.` ab. Die erfolgreiche Antwort enthält
dieselbe `calculation_id` und `status` mit dem Wert `"accepted"`. Sie bestätigt
nur die Annahme, nicht den Abschluss. Das Ergebnis kommt ausschließlich über
Redis zum Frontend.

### Authentifizierung und Fehler

Der Backend-Aufruf verwendet wie bisher einen Bearer-Token aus dem
Token-Exchange mit `typ=at+jwt` und `aud=backend`. Ein fehlender oder
ungültiger Token ergibt den gRPC-Status `UNAUTHENTICATED`. Eine gesonderte
REST-Abbildung dieses Authentifizierungsfehlers ist nicht festgelegt.

| Backend-Bedingung | gRPC-Status | Meldung beziehungsweise REST-Abbildung |
|---|---|---|
| Validierungs- oder Strukturfehler | `INVALID_ARGUMENT` | Deutscher Validierungstext; REST `422` mit `Das Backend hat die Berechnung abgelehnt: {Text}` |
| Worker nicht initialisiert | `UNAVAILABLE` | `Der Berechnungsdienst ist nicht initialisiert.`; REST `502` mit dem unveränderten SOAP-Fehlerpräfix |
| Pending-Limit erreicht | `RESOURCE_EXHAUSTED` | `Der Berechnungsdienst ist ausgelastet; bitte später erneut versuchen.`; REST `502` mit dem unveränderten SOAP-Fehlerpräfix |
| Transport- oder Deadline-Fehler | — | REST `502` mit `Der SOAP-Aufruf an das Backend ist fehlgeschlagen: {Fehlertext}` |

Die nach außen sichtbaren REST-Statuscodes und Meldungstexte bleiben
unverändert. Insbesondere bleibt das Wort `SOAP` im Präfix für Transport- und
Deadline-Fehler aus Kompatibilitätsgründen erhalten.

## 5. Asynchroner Ablauf und Datenhaltung

Der Frontend-REST-Pfad ruft das Backend synchron per gRPC zur Annahme des
Auftrags auf. Die Berechnung und Ergebnisabholung bleiben asynchron.

### Ablauf und Worker

1. Frontend validiert den REST-Request, erzeugt eine UUIDv4 und sendet
    `SubmitCalculation` per gRPC.
2. Backend validiert synchron. Bei gültiger Eingabe wird ein
    Hintergrund-Worker eingeplant und sofort eine gRPC-Antwort mit
    `status="accepted"` zurückgegeben.
3. Worker berechnet im Span `calculator.compute`, persistiert zuerst in
    PostgreSQL und wartet den Commit ab.
4. Erst nach erfolgreichem DB-Commit publiziert der Worker den Stream-Eintrag.
    So ist der Verlauf bereits lesbar, wenn das Frontend das Ergebnis erhalten
    hat.

Worker-Parallelität ist durch Semaphore begrenzt: Standard `16`, konfigurierbar
über `WORKER_MAX_CONCURRENCY`. Angenommene, noch laufende Tasks sind auf
`WORKER_MAX_PENDING` begrenzt, Standard `128`. Bei voller Warteschlange wird
nicht angenommen, sondern der gRPC-Status `RESOURCE_EXHAUSTED` mit der in
Abschnitt 4 festgelegten Meldung zurückgegeben.
Beim Shutdown wartet der Worker seine Tasks ab.
Der Backend-gRPC-Server fährt bei `SIGINT` oder `SIGTERM` mit
`serve_with_incoming_shutdown` kontrolliert herunter und lässt laufende
Requests abschließen, bevor der Prozess den Worker herunterfährt.

### PostgreSQL-Schema und Retention

```sql
CREATE TABLE IF NOT EXISTS calculations (
    id BIGSERIAL PRIMARY KEY,
    calculation_id UUID NOT NULL UNIQUE,
    operand_a NUMERIC(24, 10) NOT NULL,
    operator VARCHAR(1) NOT NULL CHECK (operator IN ('+', '-', '*', '/')),
    operand_b NUMERIC(24, 10) NOT NULL,
    result NUMERIC(36, 10) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_no_div_zero CHECK (NOT (operator = '/' AND operand_b = 0))
);

CREATE INDEX IF NOT EXISTS idx_calculations_created_at_desc
    ON calculations (created_at DESC, id DESC);

CREATE INDEX IF NOT EXISTS idx_calculations_owner_created_at_desc
    ON calculations (owner_sub, created_at DESC, id DESC);
```

Der Collector verwendet eine separate Monitoring-Rolle mit `pg_monitor`.
Anwendungsdatensätze werden nur nach fachlicher Validierung gespeichert.

Mit M11 führt `calculations` zusätzlich `owner_sub` als autoritativen
Subjekt-Claim des einreichenden Nutzers sowie `status` mit den Werten
`done`, `error` und `timeout` (Abschnitt 15). `owner_name` dient nur der
Anzeige. Eine `users`-Tabelle gibt es nicht; der IdP ist die Quelle der
Wahrheit für Konten und Rollen. Herrenlose Alt-Einträge ohne Eigentümer
werden dem Nutzer `admin` zugeordnet; gelöscht oder verborgen wird nichts.

**Retention policy:**

- Für die Rolle `user` bleiben je Nutzer (`owner_sub`) nur die
  neuesten 10 Zeilen in `calculations` gespeichert. Nach jedem Insert
  löscht das Backend in derselben Transaktion vor dem Commit alle
  älteren Zeilen dieses Eigentümers: Ranking nach
  `created_at DESC, id DESC`, gelöscht wird `rn > 10`.
- Das ist eine echte Löschung in PostgreSQL, keine reine
  Anzeigegrenze. Der Löschlauf startet erst nach dem Advisory-Lock
  `pg_advisory_xact_lock(hashtextextended(owner_sub, 0))`;
  scheitert er, wird die Transaktion nicht committet.
- Für die Rolle `admin` entfallen Advisory-Lock und Löschlauf
  vollständig (`if !owner.is_admin` in
  `services/backend/src/adapters/postgres_store.rs`). Admin-Einträge
  bleiben ungetrimmt und wachsen unbegrenzt; ein Cleanup-Job
  existiert derzeit nicht und reduziert sie nicht.
- Die Anzeige in `GET /api/history` ist davon getrennt: `user` sieht
  die neuesten 10 eigenen Einträge, `admin` die Union der neuesten 10
  je Nutzer mit höchstens 30 Zeilen. Diese Grenzen löschen nichts.
- Herrenlose Alt-Einträge erhalten den `sub` des Admin-Kontos
  (Migration `V2`) und unterliegen damit ebenfalls nicht der
  `user`-Retention.
- Wie ein Cleanup-Job ohne `sub` den Eigentümer ermittelt und welcher
  Schlüssel für den Advisory-Lock je `owner_sub` verbindlich gilt,
  bleibt ein offenes Feinkonzept (siehe Abschnitt 13 und
  fine-concept-auth.md §11.3); die Implementierung verwendet derzeit
  `hashtextextended(owner_sub, 0)`.

### Redis-Streamvertrag

- Key: `calc:result:<calculation_id>`; die UUID wird vor Verwendung validiert.
- Erfolgspayload, Feldreihenfolge:
  `status=ok`, `calculation_id`, `operand_a`, `operator`, `operand_b`,
  `result`, `created_at`, `traceparent`.
- Fehlerpayload, Feldreihenfolge:
  `status=error`, `error_code=INTERNAL_ERROR`,
  `detail=Berechnung fehlgeschlagen`, `traceparent`.
- Schreiben erfolgt als `XADD <key> MAXLEN 1 *` mit exakter, nicht
  approximativer Länge (`approximate=false`). `EXPIRE <key> 60` setzt die
  Lebensdauer auf 60 Sekunden. Beide Befehle laufen in einer nicht-
  transaktionalen Redis-Pipeline.
- Frontend liest mit `XREAD COUNT 1 BLOCK 5000 STREAMS <key> 0-0`.
  Der Redis-Pool hat mindestens 32 Verbindungen.
- Frontend wartet maximal 5000 ms auf das Stream-Ergebnis. Kein Eintrag führt
  zu HTTP `504`; ein Fehler-Event zu HTTP `502`; Redis-Ausfall beim Lesen zu
  HTTP `502`.
- gRPC-Timeout Frontend zu Backend: Connect 1,0 s und Read 2,0 s.
- Das Stream-Schema enthält ein `traceparent`-Feld und der Frontend-Reader
  kann daraus einen Span-Link bilden. Der aktuelle gRPC-Handler übernimmt das
  gRPC-Metadatum jedoch nicht in den Worker; bei gRPC-Aufträgen bleibt dieses
  Feld daher leer und es entsteht kein Backend-Trace-Link.

Falls Berechnung oder DB-Write nach der Annahme fehlschlägt, wird ein
Fehler-Event publiziert und das Frontend antwortet `502 Bad Gateway`.
Schlägt die Stream-Publikation selbst fehl, gibt es keinen bestätigten
Ergebnisweg; ein zusätzlicher Retry- oder Wiederherstellungsvertrag ist nicht
festgelegt.

## 6. Container-Topologie und Härtung

Drei isolierte Bridge-Netze:

- `edge_net`: nur `webui` und `frontend`.
- `core_net`: `frontend`, `backend`, `db`, `mq`, `otel-collector`,
  `oteltui`.
- `metrics_net` (intern, `172.30.77.0/24`): nur `webui` und
  `otel-collector` für den `stub_status`-Scrape auf `/nginx_status`;
  kein Host-Port.

Nur `webui` bindet den Host-Port an Loopback. Extern endet der Dienst am
TLS-Endpunkt `https://localhost:8140` (Abschnitt 15, FR-05); nginx
terminiert TLS am Container-Port `8140`. Der Port-Block `8140`–`8149` ist
für die WebUI bestätigt; aktuell wird `8140` verwendet. Port `8080` bleibt
im Container ausschließlich für den `stub_status`-Scrape. Andere Container
haben keine Host-Port-Bindung.

| Dienst | Image/Version gemäß Referenz | Interner Port | Netz | Healthcheck/Abhängigkeiten |
|---|---|---|---|---|
| `webui` | unprivilegiertes Nginx `1.27.5-alpine-otel` | `8080` | `edge_net`, `metrics_net` | `/healthz`; kein Compose-Healthcheck; wartet auf gesundes Frontend |
| `frontend` | Compose-Build (`services/frontend/Containerfile`): Builder `rust:1.100.1`, Runtime `debian:13.8-slim` | `8000`, TCP-Relay `4317` | beide Netze | `curl -fsS --max-time 2 http://localhost:8000/healthz`, 2-s-Request-Timeout; Intervall 10 s, Timeout 3 s, 12 Versuche, Startfrist 20 s; wartet auf DB, Redis und Backend gesund sowie Collector gestartet |
| `backend` | Compose-Build (`services/backend/Containerfile`): Builder `rust:1.100.1`, Runtime `debian:13.8-slim` | SOAP `8001`, gRPC `50051` (ohne Host-Bindung) | `core_net`, `auth_net` | `curl -fsS --max-time 2 http://localhost:8001/healthz`, 2-s-Request-Timeout; Intervall 10 s, Timeout 3 s, 12 Versuche, Startfrist 20 s; wartet auf DB und Redis gesund sowie Collector gestartet |
| `db` | Compose-Build aus `services/db`; PostgreSQL `16.6-bookworm` mit `pg_otel` | `5432` | `core_net` | `pg_isready`; Intervall 10 s, Timeout 5 s, 12 Versuche, Startfrist 10 s; Named Volume `calc_pgdata` |
| `mq` | Redis `7.4.1-alpine` | `6379` | `core_net` | authentifiziertes `PING`; Intervall 10 s, Timeout 3 s, 12 Versuche, Startfrist 5 s |
| `otel-collector` | Collector Contrib `0.114.0` | `4317`, `4318`, `13133`, `8888` | `core_net`, `metrics_net` | Healthcheck-Erweiterung auf `13133`, kein Compose-Healthcheck; wartet auf DB und Redis gesund, `oteltui` gestartet |
| `oteltui` | `otel-tui` `v0.7.6` | intern `4317` | `core_net` | interaktives TTY; kein Compose-Healthcheck und kein Host-Port |

Der Referenz-Entwurf nennt für PostgreSQL auch ein Alpine-Image; das
Compose-Build- und Containerfile verwenden tatsächlich PostgreSQL
`16.6-bookworm` mit `pg_otel`. Für die obige Laufzeitbeschreibung gilt die
verifizierte Containerkonfiguration.

Härtung gemäß Referenz: WebUI läuft als UID `101`, Frontend und Backend als
UID `10001`, Collector als `10001:10001`, `oteltui` als non-root. WebUI,
Frontend, Backend, Redis, Collector und `oteltui` nutzen schreibgeschütztes
Root-Dateisystem; wo im Compose festgelegt, `/tmp` als `tmpfs`. Capabilities
werden mit `cap_drop: [ALL]` verworfen, `no-new-privileges` gesetzt. Datenbank
verwendet ein persistentes Named Volume und setzt `no-new-privileges`.
Container-Tags sind gepinnt; keine `latest`-Tags. SELinux-Bind-Mounts tragen
`:Z`, und ein Host-Pfad wird nicht gleichzeitig mit `:Z` in mehrere Container
gemountet. Secret-Werte werden nur zur Laufzeit aus
`config/local-secrets.conf` geladen; versioniert ist ausschließlich
`config/env-template` mit Platzhaltern.
Der Frontend-Builder installiert zusätzlich `protobuf-compiler` (`protoc`) für
die tonic/prost-Codegenerierung.

## 7. Observability

### Dienste und Signalfluss

Sichtbare Service-Namen:

- `calculator-webui-browser`
- `calculator-webui-nginx`
- `calculator-frontend`
- `calculator-backend`
- `calculator-postgresql`

Redis-Infrastrukturmetriken werden erfasst; ein eigener Redis-Service-Name ist
in Abschnitt 13 eingeordnet. Browser-, Nginx- und SQL-Spans,
Infrastrukturmetriken sowie Browser- und PostgreSQL-Logs gehen über
OpenTelemetry/OTLP zum Collector und von dort zu `oteltui`. Die
Anwendungs-Spans und -metriken von Frontend und Backend entstehen dagegen
in-process (`telemetry.rs`, `snapshot()`) und werden zusätzlich per
OTLP/gRPC exportiert: `crates/calc-core/src/otlp.rs` (`calc_core::otlp`)
baut je Dienst die Exporter für Traces, Metriken und Logs auf, beide
`main.rs` starten ihn beim Prozessstart, und `telemetry.rs` leitet
Zähler, Histogramme, Spans und Logs dorthin weiter. Endpunkt ist
`OTEL_EXPORTER_OTLP_ENDPOINT` (Standard und Compose-Wert
`http://otel-collector:4317`). Der OTLP-Gateway des Frontends leitet
eingehende Signale außerdem weiter und zählt angenommene beziehungsweise
fehlgeschlagene Spans.

Collector-Endpunkte in `core_net` (der Collector hängt zusätzlich
im `metrics_net` für den Nginx-Scrape):

- OTLP/gRPC `otel-collector:4317`
- OTLP/HTTP `otel-collector:4318`
- Healthcheck `otel-collector:13133`
- Prometheus-Metriken `otel-collector:8888/metrics`

Collector-Konfiguration:

- Receiver: OTLP/gRPC und OTLP/HTTP, PostgreSQL, Redis (`stub_status`
  über `metrics_net`), `spanmetrics`.
- Prozessoren: `memory_limiter` (Prüfintervall 1 s, Limit 128 MiB,
  Spike-Limit 32 MiB), `filter/drop_healthz`, `batch` (Timeout 5 s,
  Batchgröße 512).
- Exporter: OTLP/gRPC mit unsicherem TLS innerhalb des isolierten
  Compose-Netzes zu `oteltui:4317`, für Traces, Metriken und Logs.
- Trace-Filter entfernt `/healthz` nach URL-Attributen und Span-Namen,
  PostgreSQL-Root-SELECTs von Health-/Receiver-Probes, `otel_monitor`-Abfragen
  sowie `SELECT 1`. Filter wirkt nur in der Trace-Pipeline, nicht auf
  Metriken oder Logs.
- PostgreSQL- und Redis-Receiver erfassen Servermetriken alle 30 s. Für
  PostgreSQL wird eine dedizierte Rolle mit `pg_monitor` verwendet; das
  Redis-Passwort kommt aus der Umgebung.
- Der Debug-Exporter `otlphttp/otel_mcp` ist standardmäßig deaktiviert und
  nicht Teil des normalen Exportwegs.

### Spans

| Span-Name | Komponente/Bedeutung | Attribute oder Korrelation |
|---|---|---|
| `ui.calculate` | Browser-Interaktion | Trace- und Parent-Span-Kontext |
| `calculator.calculate` | Browser-Request zum Rechnen | `http.request.method`, `url.path`, `http.response.status_code` |
| `records.load` | Browser-Request zum Verlauf | dieselben HTTP-Attribute |
| `calculator.compute` | Backend-Berechnung | `calculation.id`, `calculation.operator` |
| `frontend.result.consume` | Stream-Ergebnisabholung | `calculation.id`, `calculation.result`; optionaler Link aus gespeichertem `traceparent` |
| HTTP-Server-/Client-Spans | Browser, Nginx und REST | HTTP-Methode, URL/Pfad, Status; Trace-Kontext |
| PostgreSQL-Spans | DB-Abfragen über `pg_otel` | SQLCommenter-`traceparent`-Kommentar |

Die Rust-Dienste (axum) erzeugen keine Spans für `/otel/**` und
`/healthz`; ihre Anwendungs-Spans entstehen in-process
(`services/backend/src/telemetry.rs` beziehungsweise
`services/frontend/src/telemetry.rs`) und werden zusätzlich per
OTLP/gRPC exportiert (`crates/calc-core/src/otlp.rs`, Start in beiden
`main.rs`). OTLP-Ingest-Weiterleitungen werden ebenfalls nicht
instrumentiert. Backend- und Frontend-Service-Spans tragen die
Service-Namen aus der Tabelle.

### Metriken

| Name | Typ | Einheit | Attribute |
|---|---|---|---|
| `calculator.backend.calculations` | Counter | `1` | `operator`, `status` (`ok`, `error`, `rejected`) |
| `calculator.backend.compute.duration` | Histogram | `ms` | `operator` |
| `calculator.frontend.requests` | Counter | `1` | `operator`, `outcome` (`ok`, `error`, `rejected`, `timeout`) |
| `calculator.frontend.mq_wait.duration` | Histogram | `ms` | `operator` |
| `webui.interaction.duration_ms` | Gauge | `ms` | `interaction.name` |

PostgreSQL- und Redis-Receiver-Metriken werden ebenfalls exportiert. Die
vollständigen Namens- und Typdetails stehen in Abschnitt 13.

### Logs und Korrelation

Frontend- und Backend-Logs sind strukturierte OTel-LogRecords. Gemeinsames
Schema: Zeitstempel, Severity-Text und -Nummer, Log-Body, `service.name`,
Logger-Name, Code-Funktion und Zeilennummer. Bei aktivem Trace-Kontext werden
Trace-ID und Span-ID am LogRecord getragen. Browser-Logs nutzen denselben
OTLP-Logpfad und enthalten Service-Name, Zeitstempel, Severity, Body sowie
Trace-/Span-ID, falls vorhanden.

Anwendungslogs enthalten deutsche Ereignistexte und notwendige
Diagnosekontexte wie Operator und `calculation_id`; Secrets oder unnötige
personenbezogene Daten dürfen nicht protokolliert werden. PostgreSQL-Logs
kommen über `pg_otel`.

Der Frontend-gRPC-Client setzt einen eingehenden W3C-`traceparent` als
gRPC-Metadatum. Der Backend-gRPC-Handler liest dieses Metadatum derzeit nicht
aus und ruft den Worker mit `traceparent=None` auf. Damit wird der
HTTP-Trace-Kontext über diesen gRPC-Aufruf nicht bis zur Berechnung und zum
Redis-Stream fortgeführt; ein Span-Link auf Basis des gespeicherten
Backend-`traceparent` entsteht für diesen Weg nicht.
SQLCommenter fügt bei aktivem Trace den Kommentar
`/*traceparent='…'*/` an Datenbankabfragen an. Trace-IDs werden nicht als
hoch-kardinale Metrikdimension verwendet.

## 8. WebUI und Nginx

### Layout und Zustände

Die Oberfläche ist horizontal geteilt:

- Kopf mit Projekttitel, dem Projekthinweis `Rust` und Hinweis auf zehn
  Nachkommastellen.
- Oberes Panel "Neue Berechnung" mit Eingaben für ersten und zweiten Wert,
  Operatorauswahl `+`, `−`, `×`, `÷`, Button "Berechnen" und
  Ergebnisanzeige "Aktuelles Ergebnis".
- Unteres Panel "Letzte 10 Berechnungen", neueste zuerst, mit Nummer,
  Zeitpunkt, Rechnung und Ergebnis. Angezeigt wird je nach Rolle: `user`
  sieht die neuesten 10 eigenen Einträge; `admin` sieht die Union der
  neuesten 10 je Nutzer, höchstens 30 Zeilen (nur Anzeige, Abschnitt 3
  und Abschnitt 15, FR-06).
- Die Anmeldung erfolgt ausschließlich über die Login-Seite des IdP
  (Rauthy); die WebUI hat kein eigenes Login-Formular (FR-01).
- Unter 820 px stapelt das Eingabeformular die Ergebnis-Konsole unter den
  Eingaben; auf schmalen Ansichten werden Tabellenüberschriften ausgeblendet
  und die Historienseile umgebrochen.

Zustände und Texte:

- Anfangsergebnis: `—`; Konsolenstatus: `Bereit`.
- Während Anfrage: Buttontext `Berechnung läuft …`, `aria-busy=true`.
- Verlauf lädt: `Berechnungen werden geladen …`.
- Leerer Verlauf: `Noch keine Berechnungen vorhanden.`
- Verlauf nicht verfügbar: `Berechnungen sind momentan nicht verfügbar.`
- Verlaufsfehlerbanner: `Die letzten Berechnungen konnten nicht geladen werden.`
- ungültige Verlaufsantwort: `Ungültige Antwort beim Laden der Berechnungen.`
- ungültiger Zeitstempel: `Zeitpunkt unbekannt`.
- allgemeiner Berechnungsfehler:
  `Die Berechnung konnte nicht ausgeführt werden.`
- leeres/ungültiges Ergebnis:
  `Die Berechnung hat kein gültiges Ergebnis geliefert.`
- nicht erreichbarer Dienst: `Der Rechendienst ist momentan nicht erreichbar.`
- API-`detail` wird angezeigt, wenn vorhanden.

### Clientseitige Validierung und Zugänglichkeit

- Beide Werte müssen Dezimalzahlen sein; Komma wird vor dem Senden zu Punkt
  normalisiert. Erlaubt sind Vorzeichen, Ziffern und höchstens zehn
  Nachkommastellen, einschließlich führendem Dezimalpunkt mit Ziffern danach.
- Betrag muss zwischen −1 Billion und +1 Billion liegen.
- Division durch `0` oder negative Null wird sofort gemeldet und der
  Berechnen-Button deaktiviert. Meldung:
  `Null ist als Divisor nicht erlaubt.`
- Bei ungültigem Feld wird `aria-invalid=true` gesetzt und das Feld fokussiert.
  Das Fehlerbanner hat `role=alert`, `aria-live=assertive`,
  `aria-atomic=true`; Ergebnis nutzt `aria-live=polite`.
- Controls haben sichtbare Labels; der Operator trägt zusätzlich
  `aria-label="Rechenart"`. Verlauf ist eine nummerierte Liste mit
  zugänglichem Namen und `aria-busy`.
- Fokusdarstellung ist sichtbar. `prefers-reduced-motion` reduziert
  Übergänge.

### Nginx-Regeln

- Einziger Host-Port ist Loopback-Port `8140`; nginx terminiert TLS auf
  `https://localhost:8140` am Container-Port `8140`. Port `8080` dient
  ausschließlich dem internen `stub_status`-Scrape (FR-05).
- `server_tokens off`; Sicherheitsheader: `X-Content-Type-Options`,
  `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy` und
  Content-Security-Policy gemäß Referenzkonfiguration.

Header-Werte: `nosniff`, `DENY`, `no-referrer`,
`camera=(), microphone=(), geolocation=()` sowie
die folgende Content-Security-Policy:

```text
default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'
```

- Diese Header (einschließlich CSP) werden je Location gesetzt,
  nicht auf Server-Ebene. Proxied Antworten unter `/auth/v1/`
  behalten die CSP von Rauthy; Nginx ergänzt dort nur die
  `Permissions-Policy`.
- Statische Assets kommen nur aus dem WebUI-Image; nicht vorhandene Dateien
  erhalten `404`.
- `/api/` wird an `frontend:8000/api/` weitergeleitet, mit Rate-Limit
  `30r/s`, Burst `60`, `nodelay`; bei Überschreitung `429`.
- Exakte OTLP-Pfade für Traces, Metriken und Logs erlauben ausschließlich
  POST, höchstens 256 KiB und Rate-Limit `30r/s`, Burst `60`, `nodelay`.
  Nginx-Tracing und Trace-Kontext-Verarbeitung sind für Ingest deaktiviert.
- Andere Pfade unter `/otel/` liefern `404`, ohne Fallback auf statische
  Auslieferung.
- `/healthz` antwortet direkt mit `200`, Text `ok`, ohne Access-Log und ohne
  Tracing. Er bleibt wie `/api/health` unauthentifiziert (dokumentierte
  Ausnahme, FR-05).
- HTML-Seiten enthalten ein dynamisch eingesetztes W3C-Trace-Metaelement.
  Startseite und `/index.html` sind `no-store`; Assets `no-cache`.
- Nginx ersetzt im HTML das leere `otel-traceparent`-Metaelement durch
  Trace-ID und Span-ID des Seitenaufrufs. `etag off` und
  `if_modified_since off` gelten für HTML.

## 9. Skripte und Hooks

### Referenzskripte

- `scripts/doctor.sh`: prüft Git-Wurzel, Projektkonfiguration,
  installierte Hooks und Backlog sowie die Rust-Toolchain über
  `scripts/cargo.sh` im gepinnten Container. Fehlende optionale
  Werkzeuge sind Warnungen; echte Fehler führen zu Exit 1.
- `scripts/stack-up.sh`: prüft lokale Secrets fail-fast, optional erzeugt es
  fehlende lokale Werte mit `--init-local-secrets`; startet den Stack mit
  `podman-compose up -d --build` und wartet standardmäßig bis zu 90 Sekunden
  auf `/api/health`. `--timeout` setzt die positive ganzzahlige Wartezeit.
  `--bootstrap` führt nach der Rauthy-Bereitschaft
  `scripts/rauthy-bootstrap.sh --via-compose` aus; ohne die Option bleibt
  der Bootstrap ein separater Schritt.
- `scripts/stack-down.sh`: stoppt Stack und verwaiste Container. `--volumes`
  löscht zusätzlich `calc_pgdata`.
- `scripts/run-e2e.sh`: räumt den Stack mit Volumes ab, startet ihn mit
  lokalen Secrets, führt Playwright-E2E aus und baut den Stack per EXIT-Trap
  ab. `--keep-up` lässt ihn nach dem Test stehen.
- `scripts/run-robot.sh`: räumt den Stack mit Volumes ab, startet ihn mit
  `stack-up.sh --bootstrap`, führt die Robot-Auth-Akzeptanzsuite aus und baut
  den Stack per EXIT-Trap ab. `--keep-up` lässt ihn nach dem Test stehen.
- `scripts/reload-otel-collector.sh`: validiert die eingebundene
  Collector-Konfiguration im laufenden Container und sendet erst bei
  erfolgreicher Validierung `SIGHUP`, ohne Container-Neustart.
- `scripts/toggle-otel-debug.sh on|off|status`: schaltet ausschließlich den
  markierten, standardmäßig deaktivierten Debug-Exporter um; prüft die
  Konfiguration und löst bei laufendem Collector validiertes Live-Reload aus.

Im Rust-Projekt gelten die durch `AGENTS.md` festgelegten Cargo- und
Doctor-Befehle. Das Rust-Toolchain-Containerimage ist festgelegt:
`scripts/cargo.sh` nutzt standardmäßig
`localhost/calc-rust-toolchain:1.100.1` (per `RUST_TOOLCHAIN_IMAGE`
überschreibbar; Basis `rust:1.100.1` laut
`.tools/rust-toolchain.Containerfile`). Der Startbefehl für den fertigen
Compose-Stack ist `scripts/stack-up.sh` (siehe oben).

### Hooks

Der Autohook-Dispatcher installiert gemeinsame Hook-Einstiege, funktioniert
auch in Worktrees, führt alle Skripte eines Hook-Typs in Sortierreihenfolge
aus und gibt den ersten Fehlerstatus zurück. `post-index-change` und
`reference-transaction` sind standardmäßig ausgenommen.

Das Rust-Projekt prüft:

- `pre-push`: Pushes auf `main` und den ermittelten Default-Branch blockieren;
  gepushte Tags werden mit der Projektversion abgeglichen.
- `commit-msg`: Conventional-Commit-Betreff und Rollenschreibhoheit werden
  geprüft. Der `Role:`-Trailer ist Pflicht. Außerhalb von Merge-Commits werden
  nur gestagte hinzugefügte, geänderte, umbenannte und kopierte Dateien gegen
  die Schreibbereiche geprüft; Löschungen werden nicht erfasst. Bei
  Merge-Commits bleibt der Trailer Pflicht, die Pfadprüfung entfällt.
- `pre-commit`: Qualität und Hygiene gemäß `docs/quality.md`; dazu gehören
  Shellcheck, yamllint, JSON-Validierung, Secret-Scan sowie bei Rust-Änderungen
  `cargo fmt` und `cargo clippy`. Ein zusätzlicher Schutz lehnt direkte
  Commits auf `main` ab; Merge-Commits mit vorhandenem `MERGE_HEAD` sind
  erlaubt.

Die konkrete Rust-Hookliste und ihre Prüfungen sind in
[docs/quality.md](quality.md) festgehalten. Der Rust-Hook `pre-commit` prüft
Qualität, Hook-Hygiene und Secrets wie dort beschrieben.

## 10. Teststrategie

- **Unit:** Dezimalpräzision, Validierung und Null-Regel; Festkomma und
  Zeitstempel; Protobuf-Nachrichten, gRPC-Status und Nachrichtengröße;
  OTel-Helfer; Workergrenzen, Hooks und Doctor.
- **Integration:** REST → gRPC-Annahme/Fehler → Worker → DB vor Stream;
  Protobuf-Vertrag; Erfolg und DB-Fehlerpfad; Stream-Lesen und 60-s-TTL;
  per-User-Top-10-Sortierung; Trace-Korrelation und OTLP-Gateway. Externe
  Systeme dürfen kontrolliert durch Fakes/Testdouble ersetzt werden,
  während echte Verträge zwischen Frontend und Backend laufen.
- **End-to-End:** vollständiger Compose-Stack über den einzigen exponierten
  TLS-Endpunkt `https://localhost:8140`; Browser-Login über die IdP-Seite,
  `/api/health` (unauthentifiziert), Layout, alle vier Operatoren, mehr als
  zehn Berechnungen je Nutzer, je Nutzer exakt die neuesten eigenen zehn
  Einträge und Null-Division-Sperre. Collector muss angenommene Spans,
  Metrikpunkte und LogRecords melden, keine fehlgeschlagenen Spans.
- **Shell-Tests:** Bats prüft Doctor- und Hook-Verhalten.

Die Rust-Abbildung der Tests muss ihre Ebene und ihren Vertragsumfang
beibehalten. Dateinamen und Playwright-Ausführung sind in Abschnitt 13
einzugeordnet.

## 11. Rust-Stack

Verbindliche Entscheidungen:

- Die Rust-Toolchain läuft ausschließlich im Container über
  `scripts/cargo.sh`; der Host hat kein Rust.
- Das Wurzelmanifest `Cargo.toml` ist zugleich Paket
  `verteilter-taschenrechner` in Version `0.1.0` mit leerer Bibliothek
  `src/lib.rs` und Workspace mit den Mitgliedern `crates/calc-core`,
  `services/backend`, `services/frontend`; `tests` ist aus dem Workspace
  ausgeschlossen. Kein Manifest verwendet Workspace-Vererbung.
- `crates/calc-core` ist der Domänenkern: eigener Dezimaltyp auf Basis von
  `num-bigint` mit Mantisse und Skala, Präzision 60 signifikante Stellen,
  Rundung `ROUND_HALF_UP`, Quantisierung auf zehn Nachkommastellen,
  Festkomma-Formatierung ohne wissenschaftliche Notation; Validierung und
  OTel-Helfer.
- `services/backend` ist Bibliothek `calc_backend` plus Binär: gRPC-Server auf
  internem Port 50051, zusätzlicher SOAP-Server und HTTP-Liveness auf Port
  8001, Worker mit Semaphore und Pending-Limit,
  `tokio-postgres` mit `deadpool-postgres`, Redis-Publisher.
- `services/frontend` ist Bibliothek `calc_frontend` plus Binär: `axum` und
  `tokio`, REST auf Port 8000, gRPC-Client zum Backend, `reqwest` für das
  OTLP-Gateway, Redis-`XREAD`, Verlauf aus PostgreSQL, TCP-Relay von Port
  4317 zum Collector.
- `services/webui` bleibt statisch: HTML, CSS, JavaScript und Nginx,
  unverändert gegenüber dem Referenzprojekt.
- `tests/` ist ein eigenständiges Workspace mit Pfadabhängigkeiten auf die
  Projekt-Crates; `tests/Cargo.toml` ist ein Manifest und gehört dem Smith,
  die Testdateien gehören dem Prover.
- Abhängigkeiten sind gepinnt; keine `*`-Anforderungen.
- Spans, Metriken und Logs behalten die Namen, Attribute und Einheiten des
  Referenzprojekts.

## 12. Governance und Selbstgeschlossenheit

- Branch-Muster:
  `^M[0-9]+(\.[0-9]+)?/task-[0-9]+(\.[0-9]+)?(-[a-z0-9-]+)?$`.
- Jeder Task hat genau einen Feature-Branch und Worktree unter `worktrees/`;
  Branch- und Worktree-Name sind identisch.
- Haupt-Checkout bleibt auf `main`. Nach grünen Gates erfolgt der
  lokale Merge mit `git merge --no-ff`; die Veröffentlichung nach
  GitHub läuft per Feature-Branch und Pull Request gegen `main`
  (Remote `upstream`), nie per Direkt-Push auf `main`.
- Commit-Nachrichten folgen Conventional Commits; jeder Commit trägt
  `Role:`- und `Task:`-Trailer.
- Einmaliges Bootstrap-Anlegen von Milestone und Tasks darf auf `main`
  erfolgen, weil vorher keine gültige Task-ID existiert. Danach gilt die
  Task-Pflicht ohne Ausnahme.
- Dokumentation, Fehlermeldungen und Kommunikation sind deutsch;
  Code-Bezeichner und Commit-Typen englisch.

## 13. Nicht festgelegte Details

- Konkrete Farben und Typografie sind freie visuelle Ausgestaltung; das
  zweigeteilte Layout und seine Bedienelemente sind verbindlich.
- Startup-Backoff-Parameter und interne Modulschneidung sind nicht festgelegt.
- Vollständige Namen, Typen, Einheiten und Attribute der PostgreSQL- und
  Redis-Infrastrukturmetriken sind nicht festgelegt.
- Ein eigener Redis-Service-Name ist nicht festgelegt.
- Zusätzlicher Retry- oder Wiederherstellungsvertrag nach fehlgeschlagener
  Stream-Publikation ist nicht festgelegt.
- Ein gesondertes gRPC-Antwortgrößenlimit ist nicht festgelegt.
- Eine Coverage-Mindestschwelle ist nicht festgelegt.
- Das Fehlerformat für Datenbankfehler im Verlauf ist in Abschnitt 3
  festgelegt (Präzisiert gemäß Befund B-002 aus TASK-57.2.1).
- Konkrete Rust-Testdateinamen und Playwright-Ausführung für den Rust-Stack
  sind nicht festgelegt.
- Werkzeuge und Konfiguration für das Testen der Rust-Containerimages sind
  nicht festgelegt.
- Wie ein Cleanup-Job ohne `sub` den Eigentümer für die Retention
  ermittelt, ist nicht festgelegt; das legt das Feinkonzept fest.
- Konfigurationsdetails für OIDC-Extension im Collector und
  `pg_otel`-Telemetrie-Auth sind offen (Abschnitt 10.3).

## 14. Quellen

Die folgenden Verweise auf das Referenzprojekt
`Verteilter-Taschenrechner-Python` sind **ungepinnte
Referenzen**: Sie nennen Pfade ohne Commit-Pin, Tag oder
sonstige Versionsangabe. Welche Fassung des Referenzprojekts
gemeint war, ist aus diesem Repository allein nicht
rekonstruierbar; maßgeblich für dieses Projekt ist der
verlinkte Stand in den Abschnitten oben.

- Freigegebenes Design und Implementierung des Referenzprojekts:
  `Verteilter-Taschenrechner-Python/docs/superpowers/specs/`
  (Datei `2026-12-06-verteilter-taschenrechner-design.md`,
  ohne Commit-Pin).
- Architektur: Referenzprojekt `docs/architecture.md`
  (ohne Commit-Pin).
- Observability: Referenzprojekt `docs/observability.md`
  (ohne Commit-Pin).
- Fachprinzipien, Sicherheit, Qualität und Tests: Referenzprojekt
  `docs/principles.md`, `docs/security.md`, `docs/quality.md` und
  `tests/**` (ohne Commit-Pin).
- Rust-Governance und Toolchain: [AGENTS.md](../AGENTS.md).
- Authentifizierung, Rollen und per-User-Historie:
  [PDR-002](pdr-0002-auth-rollen-und-per-user-historie.md).
- Umsetzung über IdP und TLS:
  [ADR-002](adr-0002-auth-idp-tls.md).

## 15. Authentifizierung, Rollen und per-User-Historie (M11)

Dieser Abschnitt ist normativ und ergänzt die Abschnitte 1, 3, 5, 6
und 8 um die Entscheidungen aus
[PDR-002](pdr-0002-auth-rollen-und-per-user-historie.md) und
[ADR-002](adr-0002-auth-idp-tls.md). Es gibt die Rollen `admin` und
`user`; die Rollen kommen aus dem Token des IdP (Rauthy).
Mäßiglich für Berechtigungen ist serverseitig `owner=sub`; einem
vom Client übermittelten Eigentümer wird nicht vertraut.

- **FR-01 – Anmeldung über den IdP:** Die einzige Login-Seite ist
  die Seite des IdP (Rauthy); die WebUI hat kein eigenes
  Login-Formular. Ein BFF im Frontend hält die Session in einem
  Cookie mit `HttpOnly`, `Secure` und `SameSite`; das Access-Token
  bleibt nur im Speicher und wird nicht im `localStorage` abgelegt.
- **FR-02 – Token-Prüfung je Komponente:** Jede Komponente
  validiert empfangene Tokens selbst: `iss`, `exp`, die eigene
  `aud` sowie `typ` `at+jwt`. Ein `id_token` wird nie als
  Bearer-Token akzeptiert.
- **FR-03 – Rollen und Eigentum:** Es gibt die Rollen `admin` und
  `user`; sie kommen aus dem Token. `owner=sub` wird serverseitig
  erzwungen. Service-zu-Service-Aufrufe nutzen `client_credentials`
  mit je eigenem Client und eigener Audience. Der Frontend-gRPC-Aufruf
  verwendet den per Token-Exchange erhaltenen Bearer-Token mit
  `typ=at+jwt` und `aud=backend`; ein fehlender oder ungültiger Token ergibt
  `UNAUTHENTICATED`.
- **FR-04 – OTLP-Endpunkt:** Die Gateway-Pfade verlangen eine
  Session (anonym `401` mit Bearer-Challenge vor dem Handler);
  das Frontend reicht den Authorization-Header an den Collector
  weiter. Die OTLP-Receiver des Collectors authentifizieren die
  Produzenten per OIDC (Audience `otlp-collector`); ungültige
  Telemetrie wird verworfen, die Berechnung läuft weiter. Nginx
  prüft das Token nicht selbst. (Präzisiert gemäß Befund B-003 aus
  TASK-57.2.1)
- **FR-05 – TLS-Endpunkt und Health-Ausnahme:** Externer Endpunkt
  ist `https://localhost:8140` mit Leaf-Zertifikaten der
  `dev-step-ca` (SANs `localhost` und `webui`); nginx terminiert
  TLS. `/healthz` und `/api/health`
  sind als dokumentierte Ausnahme unauthentifiziert.
- **FR-06 – Per-User-Historie und Einzelzugriff:** Ein Nutzer sieht
  die neuesten 10 eigenen Einträge; `admin` sieht die Union der
  neuesten 10 je Nutzer, höchstens 30 Zeilen (nur Anzeige). Die
  Retention auf die neuesten 10 gilt nur für die Rolle `user`;
  Einträge von `admin` bleiben ungetrimmt. Wie ein Cleanup-Job ohne
  `sub` den Eigentümer ermittelt, bleibt Aufgabe des Feinkonzepts.
  Timeout-Einträge werden mit Status `timeout` persistiert. Bei
  `GET /api/results/{id}` ist der eigene Eintrag immer lesbar;
  fremde `done`- und `error`-Einträge nur als `admin`; fremde
  `timeout`-Einträge nie. Jeder Fehlschlag antwortet einheitlich
  mit derselben `404`, ohne die Existenz des Eintrags offenzuleg.

### Akzeptanz zu FR-01 bis FR-06

- Anmeldung ist nur über die IdP-Seite möglich; ohne Session sind
  weder Rechnen noch Historie verfügbar. (FR-01)
- Tokens mit falschem `iss`, abgelaufener `exp`, fremder `aud`,
  falschem `typ` oder als `id_token` werden je Komponente
  abgelehnt. (FR-02, FR-03)
- `user` sieht nur die neuesten 10 eigenen Einträge; `admin` sieht
  aus der Union je Nutzer höchstens 30 Zeilen. (FR-06)
- Für `user` bleiben nur die neuesten 10 gespeichert; Einträge von
  `admin` bleiben ungetrimmt. (FR-06)
- Fremde `timeout`-Einträge sind auch für `admin` nicht lesbar;
  fremde `done`- und `error`-Einträge nur als `admin`; Fehlschläge
  sind einheitlich `404`. (FR-06)
- Telemetrie ohne gültiges Token wird still verworfen, die
  Berechnung läuft weiter. (FR-04)
- OTLP-Pfade ohne Session antworten `401` mit Bearer-Challenge;
  `/healthz` und `/api/health` bleiben die einzigen offenen
  Ausnahmen. (FR-04, FR-05)
- Der Stack ist extern nur über `https://localhost:8140`
  erreichbar; `/healthz` und `/api/health` antworten ohne
  Anmeldung. (FR-05)
