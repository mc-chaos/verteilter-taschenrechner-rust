# Design: Authentifizierung, Rollen und per-User-Historie

[README.md](../README.md) → [docs/index.md](index.md) →
**design-auth.md**

Dieses Feinkonzept konkretisiert die Entscheidungen aus
[PDR-002](pdr-0002-auth-rollen-und-per-user-historie.md) und
[ADR-002](adr-0002-auth-idp-tls.md) sowie
[SPECS.md](SPECS.md#15-authentifizierung-rollen-und-per-user-historie-m11)
für die Umsetzung in `M11` (`TASK-33.6`). Es beschreibt das
festgelegte Design, nicht den heutigen, noch anonymen
Ist-Zustand. Unsicheres ist in Abschnitt 12 als offen
gekennzeichnet; dort wird nichts stillschweigend ergänzt.

## 1. Ziel und Geltungsbereich

Ziel ist der Übergang vom anonymen Betrieb zu `M11`:

- Jede Komponente authentifiziert ihre Aufrufer, auch bei
  Service-zu-Service-Aufrufen.
- Die Anmeldung erfolgt ausschließlich über die Login-Seite
  des IdP (Rauthy); die WebUI hat kein eigenes Login-Formular.
- Rollen `admin` und `user` kommen aus dem Token des IdP.
- Die Historie ist je Nutzer getrennt; der Einzelabruf ist
  serverseitig durch `owner=sub` begrenzt.
- Extern endet der Stack an `https://localhost:8443`; `nginx`
  terminiert die TLS-Verbindung mit Leaf-Zertifikaten der
  Dev-CA `step-ca`. Ausnahme ohne Authentifizierung bleiben
  `/healthz` und `/api/health` (Abschnitt 11 und SPECS §15).

Geltungsbereich dieses Dokuments sind Login und Session,
Berechnung, Historie und Einzelabruf, Telemetrie,
Datenmodell und Fehlersemantik. Konkrete Client-IDs,
Secrets und Rauthy-Einstellungen sind nicht Gegenstand
dieser Festlegung, soweit sie Abschnitt 12 offen lässt.

## 2. Komponenten und Trust Boundaries

| Komponente | Vertrauenszone | Prüft / Aufgabe |
|---|---|---|
| Browser | außerhalb, Loopback `8443` | legt Session-Cookie vor |
| `nginx` (`webui`) | `edge_net`, `metrics_net` | TLS-Terminierung, Rate-Limit |
| Frontend/BFF | `edge_net`, `core_net` | Token-Prüfung, Token-Exchange |
| Backend | `core_net` | Token-Prüfung, `owner=sub` |
| Postgres (`db`) | `core_net` | native Auth je DB-Rolle |
| Redis (`mq`) | `core_net` | native Auth |
| OTel-Collector | `core_net`, `metrics_net` | OIDC gegen IdP-JWKS |
| Rauthy | Compose-intern, offen (§12) | IdP: `sub`, Rollen, Tokens |
| `step-ca` | Compose-intern, offen (§12) | Dev-CA, Leaf-Zertifikate |
| `oteltui` | `core_net` | Ansicht; keine Prüfung genannt |

`nginx` reicht den `Authorization`-Header bei OTLP
unverändert durch; eine Token-Prüfung ist `nginx` in den
Quellen nicht zugewiesen. Über `nginx` sind nur
OIDC-Endpunkte und die Login-UI von Rauthy erreichbar;
Admin-Pfade antworten mit `403` (Abschnitt 11;
Allowlist verifiziert, TASK-33.16, Abschnitt 12).

Jede empfangende Komponente validiert empfangene Tokens
selbst: `iss`, `exp`, die eigene `aud` und `typ` `at+jwt`.
Ein `id_token` wird nie als Bearer-Token akzeptiert. Das
Backend vertraut dem Frontend nicht; `owner=sub` wird
serverseitig erzwungen. Die bestehende Netztrennung aus
[SPECS.md](SPECS.md#6-container-topologie-und-härtung)
(`edge_net`, `core_net`, internes `metrics_net`) bleibt
unverändert; die Netz-Zugehörigkeit von Rauthy und
`step-ca` ist in den Quellen nicht festgelegt (§12).

## 3. Identitäten und Clients

Es gibt drei Nutzer und zwei Rollen: Der Nutzer `admin`
hat die Rolle `admin`; die Nutzer `user1` und `user2`
haben die Rolle `user`. Konten und Rollen führt allein
Rauthy; eine `users`-Tabelle gibt es nicht (Abschnitt 9).

| OIDC-Client | Zweck | Audience |
|---|---|---|
| Browser-/BFF-Client | Login mit PKCE im BFF | nicht benannt (§12) |
| Backend-Client | Aufruf Frontend → Backend | `backend` |
| Operator-Client | Betriebsaufrufe | nicht benannt (§12) |
| Collector-Client | Telemetrie zum Collector | `otlp-collector` |

Der Browser-Login nutzt einen vertraulichen OIDC-Client
mit Authorization Code und PKCE (Abschnitt 4). Das
Frontend tauscht den User-Token per Token-Exchange aus
(`sub` bleibt erhalten, Audience ist das Backend).
Service-zu-Service-Aufrufe nutzen `client_credentials` je
Workload-Client mit eigener Audience und minimalem Scope.
Konkrete Client-IDs und Scopes außer den Audiences
`backend` und `otlp-collector` nennen die Quellen nicht
(§12).

Zusätzlich behalten Datenbank und Redis ihre native Auth
mit getrennten Rollen: Das Frontend liest, das Backend
schreibt und hält die Retention, der Migrator führt die
DDL aus, der OTel-Monitor liest nur. Diese DB-Rollen sind
keine OIDC-Clients.

## 4. Login- und Session-Ablauf

1. Der Browser meldet sich ausschließlich über die
   Login-Seite von Rauthy an. Die WebUI hat kein eigenes
   Login-Formular.
2. Der Login läuft als Authorization Code mit PKCE
   (`S256`) über den vertraulichen Browser-/BFF-Client.
3. Der BFF im Frontend führt den Callback unter
   `/login/oauth2/code/rauthy` aus.
4. Der BFF setzt ein Session-Cookie mit `HttpOnly`,
   `Secure` und `SameSite`.
5. Das Access-Token bleibt nur im Speicher und wird nicht
   im `localStorage` abgelegt; auch ein Refresh-Token
   liegt nicht im `localStorage`. Wo ein Refresh-Token
   darüber hinaus verwahrt wird, legen die Quellen nicht
   fest (§12).
6. Das Refresh läuft still bis zum Ende der IdP-Session.
7. Das Logout ist RP-initiiert.

Ohne Session sind weder Rechnen noch Historie verfügbar
(SPECS §15, Akzeptanz zu FR-01).

## 5. Berechnungs-Ablauf

1. Der Browser sendet `POST /api/calculate` über `nginx`
   (TLS-Terminierung auf `8443`) an das Frontend.
2. Das Frontend prüft das Token selbst (`iss`, `exp`,
   eigene `aud`, `typ`). Es validiert die Eingabe, vergibt
   die `calculation_id` und tauscht den User-Token per
   Token-Exchange aus (`sub` bleibt, Audience `backend`).
   Für Service-zu-Service-Aufrufe steht der Backend-Client
   mit `client_credentials` bereit; die genaue Kombination
   beider Verfahren auf einem Aufruf ist offen (§12).
3. Das Frontend sendet `SubmitCalculation` per gRPC an das
   Backend. Für diesen Aufruf wird der per Token-Exchange
   erhaltene Bearer-Token mit `typ=at+jwt` und
   `aud=backend` verwendet (Vertrag in
   [SPECS.md](SPECS.md#4-grpc-vertrag)).
4. Das Backend prüft das Token gegen seine eigene
   Audience und setzt `owner` serverseitig auf `sub` aus
   dem Token. Ein vom Client übermittelter Eigentümer
   wird nicht übernommen.
5. Der Worker persistiert zuerst in PostgreSQL und wartet
   den Commit ab; erst danach publiziert er den
   Redis-Stream. Das Frontend liest das Ergebnis aus dem
   Stream und antwortet dem Browser.
6. Kommt kein Stream-Ergebnis im Wartefenster an, antwortet
   das Frontend mit `504` (SPECS §3) und der Eintrag wird
   mit Status `timeout` persistiert. Ein solcher Eintrag
   ist nur für den einreichenden Nutzer lesbar (§6).

## 6. Historie und Einzelabruf

Die Anzeige folgt §15 FR-06 und PDR-002 D2:

- Ein Nutzer mit Rolle `user` sieht die neuesten 10
  eigenen Einträge, neueste zuerst (`created_at DESC`,
  `id DESC`).
- Ein Nutzer mit Rolle `admin` sieht die Union der
  neuesten 10 Einträge je Nutzer, höchstens 30 Zeilen.
  Diese Begrenzung gilt nur für die Anzeige, nicht für
  die Retention (Abschnitt 9 und 10).
- Die Daten kommen direkt aus PostgreSQL.

Für `GET /api/results/{id}` gilt:

| Fall | Eigentümer | `user` (fremd) | `admin` (fremd) |
|---|---|---|---|
| eigener `done`/`error`/`timeout` | lesbar | — | — |
| fremder `done`/`error` | — | `404` | lesbar |
| fremder `timeout` | — | `404` | `404` |
| nicht vorhanden | `404` | `404` | `404` |

Jeder Fehlschlag antwortet mit derselben `404` und legt
die Existenz (oder Nichtexistenz) des Eintrags nicht
offen. Die Prüfung erfolgt serverseitig; eine nur
clientseitige Filterung genügt nicht. Fremde
Timeout-Einträge sind auch für `admin` nie lesbar.

## 7. Telemetrie

- Telemetrie des Browsers ohne gültiges Token wird still
  verworfen; die Berechnung läuft weiter. Sie trägt kein
  Access-Token für den Collector.
- Frontend und Backend senden ihre Telemetrie mit
  Client-Credentials beziehungsweise einem gültigen Token
  an den Collector (Abschnitt 3).
- Der Collector authentifiziert per OIDC gegen das
  IdP-JWKS und prüft `iss`, `exp`, `typ` `at+jwt` sowie
  die Audience `otlp-collector`. Ein ungültiger Token
  führt zu `401` und wird still verworfen; ein `id_token`
  wird abgelehnt. Telemetrie ganz ohne Token wird
  ebenfalls still verworfen.
- `nginx` ratenbegrenzt die OTLP-Pfade und reicht den
  `Authorization`-Header unverändert durch, damit
  Gateway beziehungsweise Collector downstream prüfen
  können.

Offen bleibt, ob `pg_otel`- und `nginx`-Telemetrie
Auth-Header senden können (Abschnitt 12).

## 8. Rechte-Matrix

| Aktion | `user` | `admin` | ohne Identität |
|---|---|---|---|
| Rechnen | ja | ja | nein (`401`) |
| Eigene Historie | ja, max. 10 | ja, max. 10 eigene | nein (`401`) |
| Fremde Historie anzeigen | nein | ja, Union max. 30 | nein (`401`) |
| Fremden `done`/`error` öffnen | nein (`404`) | ja | nein (`401`) |
| Fremden `timeout` öffnen | nein (`404`) | nein (`404`) | nein (`401`) |
| Telemetrie senden (Browser) | verworfen | verworfen | verworfen |

Frontend und Backend als Service-Clients senden Telemetrie
mit gültigem Token für die Audience `otlp-collector`;
ungültige oder fehlende Tokens werden am Collector still
verworfen (§7). Eigene Einträge jeder Art, auch eigene
`timeout`-Einträge, sind für den Eigentümer immer lesbar
(§6).

## 9. Datenmodell

Die Tabelle `calculations` erhält die Felder:

| Feld | Bedeutung |
|---|---|
| `owner_sub` | autoritativer Subjekt-Claim, der Eigentümer |
| `owner_name` | nur Anzeige, keine Berechtigung |
| `status` | `done`, `error` oder `timeout` |

Index: `(owner_sub, created_at DESC, id DESC)`. Typen und
`NOT NULL`-Festlegung der neuen Felder nennen die Quellen
nicht; sie sind Teil der Migration. Schemaänderungen
laufen über versionierte SQL-Migrationen (refinery mit dem
vorhandenen `tokio-postgres`) in einem eigenen
Migrationsschritt; `services/db/01-init.sh` schrumpft auf
Extensions und Monitor-Rolle.

Eine `users`-Tabelle gibt es nicht; Rauthy ist die Quelle
der Wahrheit für Konten und Rollen. Herrenlose
Alt-Einträge ohne Eigentümer werden dem Nutzer `admin`
zugeordnet; nichts wird gelöscht oder verborgen. Danach
gelten die Anzeige- und Retention-Regeln aus Abschnitt 6
und 10.

## 10. Anzeige- und Retention-Algorithmen als SQL-Skizzen

Die folgenden Skizzen zeigen die Algorithmen; Platzhalter
wie `$owner_sub` stehen für den serverseitig ermittelten
Wert aus dem Token, nie für Client-Eingaben.

Per-User-Anzeige (Rolle `user`, neueste 10 eigene):

```sql
SELECT *
FROM calculations
WHERE owner_sub = $owner_sub
ORDER BY created_at DESC, id DESC
LIMIT 10;
```

Admin-Ansicht: Union der neuesten 10 je Nutzer, insgesamt
höchstens 30 Zeilen (nur Anzeige):

```sql
SELECT id, owner_sub, owner_name, status, created_at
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

Retention: nur Rolle `user`, im Backend-Insert mit
Advisory-Lock; `admin` bleibt ungetrimmt. Die Rolle steht
nicht in `calculations`; der Aufrufer muss sie aus dem
Token kennen. Wie ein Cleanup-Job ohne `sub` Eigentümer
und Rolle ermittelt, bleibt offen (§12).

```sql
BEGIN;
-- Advisory-Lock je owner_sub; Schluesselwahl offen (§12)
-- nur ausfuehren, wenn die Rolle des Eigentuemers `user` ist
DELETE FROM calculations
WHERE owner_sub = $owner_sub
  AND id IN (
      SELECT id
      FROM (
          SELECT id,
                 ROW_NUMBER() OVER (
                     PARTITION BY owner_sub
                     ORDER BY created_at DESC, id DESC
                 ) AS rn
          FROM calculations
          WHERE owner_sub = $owner_sub
      ) AS ranked
      WHERE rn > 10
  );
COMMIT;
```

## 11. Fehlersemantik

| Status | Fall | Semantik |
|---|---|---|
| `401` | fehlende/ungültige Identität | mit `WWW-Authenticate`-Challenge |
| `403` | gültige Identität ohne Recht | nur, wo Offenbarung zulässig ist |
| `404` | `GET /api/results/{id}` schlägt fehl | einheitlich, ohne Offenbarung |

Fehlt eine gültige Identität oder ist sie ungültig, folgt
`401` mit Challenge im `WWW-Authenticate`-Header; das
konkrete Format der Challenge legen die Quellen nicht
fest (§12). Ein `403` ist nur bei gültiger Identität ohne
Recht vorgesehen, etwa für die Admin-Pfade von Rauthy
über `nginx` (Abschnitt 2). Beim Einzelabruf nach §6 gilt
abweichend immer einheitlich `404`, damit weder Existenz
noch Status fremder Einträge offenbart werden. Für
Telemetrie gilt §7: ungültiger Token am Collector `401`
und still verworfen, die Berechnung läuft weiter.

Unauthentifiziert bleiben nur die dokumentierten
Health-Ausnahmen `/healthz` und `/api/health`.

## 12. Offene Punkte und Risiken

- **Cleanup-Job ohne `sub`:** Wie der Job ohne Token den
  Eigentümer und die Rolle (`user` gegen `admin`) für die
  Retention ermittelt, ist nicht festgelegt (SPECS §13).
  Ebenso offen ist die Schlüsselwahl für den
  Advisory-Lock je `owner_sub` (§10).
- **Telemetrie-Auth von `pg_otel` und `nginx`:** Beide
  können möglicherweise keine Auth-Header senden; ihre
  Signale würden dann still verworfen (§7).
- **`admin`-Sub nach Rauthy-Neuaufbau:** Bei einem neuen
  Rauthy-Volume ändert sich die `admin`-Sub; die
  Zuordnung herrenloser Alt-Einträge (§9) muss dann
  erneut geprüft werden.
- **Unverifizierte Rauthy-Details:** Claim-Name der
  Rollen, konkrete Client-IDs und Scopes sowie das
  reproduzierbare Seeding sind in ADR, PDR und SPECS
  nicht verifiziert und gegen Rauthy 0.38.3 zu prüfen.
  Die Admin-Pfad-/Login-Allowlist unter `/auth/v1/`
  ist dagegen verifiziert (TASK-33.16; Tabelle in
  [security.md](security.md#idp-allowlist-von-nginx)).
- **Weitere Festlegungen:** Netz-Zugehörigkeit von
  Rauthy und `step-ca`, genaue Kombination von
  Token-Exchange und Backend-Client-Credentials (§5),
  Verwahrung des Refresh-Tokens (§4) und Format der
  `WWW-Authenticate`-Challenge (§11) bleiben offen.
- **Bekannte Risiken:** Einträge von `admin` wachsen
  unbegrenzt, weil die Retention für `admin` nicht gilt.
  Interne Strecken bleiben Klartext-HTTP; dieses
  Restrisiko ist benannt, nicht behoben. Rauthy ist eine
  `0.x`-Version und muss gepinnt bleiben; für den
  Renewal-Daemon der Leaf-Zertifikate werden Credentials
  des JWK-Provisioners benötigt.
