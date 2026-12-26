# ADR-002: AuthN/AuthZ, IdP, TLS und per-User-Historie

[README.md](../README.md) → [docs/index.md](index.md) →
**adr-0002-auth-idp-tls.md**

Vorlage: [templates/adr.md](templates/adr.md). Dieses Dokument
hält die Entscheidung fest; die Produktentscheidungen stehen
in [PDR-002](pdr-0002-auth-rollen-und-per-user-historie.md).

- **Status:** accepted
- **Datum:** 2026-12-14
- **Autor:** `governance`
- **Task-ID:** `TASK-33.4`

## Kontext

Heute gibt es keine Authentifizierung und keine
Autorisierung (AuthN/AuthZ). Die Historie ist global, sie wird
ohne TLS über HTTP und einen Host-Port ausgeliefert, und der
OTLP-Endpunkt ist ohne Authentifizierung erreichbar.

M11 verlangt dagegen: Jede Komponente authentifiziert ihre
Aufrufer, auch Service-zu-Service-Aufrufe. Dazu kommen ein
Rollenmodell, Multi-User-Betrieb mit Historie je Nutzer, ein
IdP im Compose-Setup, dessen Login-Seite akzeptiert wird, und
TLS über eine eigene Dev-CA (`step-ca`). Die ursprüngliche
Portentscheidung war 8443, weil `cap_drop ALL` privilegierte
Ports verbietet.

**Aktueller Stand (TASK-91):** Der WebUI-Port wurde auf
`8140` im bestätigten Block `8140`–`8149` verschoben und
bleibt unprivilegiert. Die Begründung dieser ADR, einen
unprivilegierten Port wegen `cap_drop ALL` zu verwenden,
gilt weiterhin.

## Entscheidungen

1. **IdP:** Rauthy 0.38.3, per Tag gepinnt, läuft im
   Compose-Setup. Seine Login-Seite ist die Anmeldung; die
   WebUI hat kein eigenes Login-Formular.
2. **Eine Origin:** nginx terminiert TLS auf
   `https://localhost:8140`. Rauthy wird intern per HTTPS mit
   einem `step-ca`-Zertifikat erreicht. Issuer ist
   `https://localhost:8140/auth/v1/`. Über nginx sind nur
   OIDC-Endpunkte und die Login-UI erreichbar; Admin-Pfade
   antworten mit `403`.
3. **Browser-Login:** Authorization Code mit PKCE (`S256`) und
   vertraulichem OIDC-Client. Ein BFF im axum-Frontend führt
   den Callback unter `/login/oauth2/code/rauthy` aus und
   setzt ein `HttpOnly`-/`Secure`-/`SameSite`-Session-Cookie.
   Das Access-Token bleibt nur im Speicher; kein
   Refresh-Token im `localStorage`. Das Logout ist
   RP-initiiert; stilles Refresh läuft bis zum Ende der
   IdP-Session.
4. **Token-Prüfung:** Jede empfangende Komponente validiert
   Tokens selbst: `iss`, `exp`, die eigene `aud` und `typ`
   `at+jwt`. Ein `id_token` wird nie als Bearer-Token
   akzeptiert. Rollen (`admin`, `user`) kommen aus dem
   Token. Das Backend vertraut dem Frontend nicht:
   `owner=sub` wird serverseitig erzwungen. Das Frontend
   tauscht den User-Token per Token-Exchange (`sub` bleibt
   erhalten, Backend als Audience).
5. **Service-zu-Service:** `client_credentials` je
   Workload-Client mit eigener Audience und minimalem Scope.
   DB und Redis behalten native Auth mit getrennten Rollen:
   Das Frontend liest, das Backend schreibt und hält die
   Retention, der Migrator führt DDL aus, der OTel-Monitor
   liest nur.
6. **OTLP:** Der Collector authentifiziert per OIDC gegen das
   IdP-JWKS (`iss`, Audience `otlp-collector`). Ein
   ungültiger Token führt zu `401` und wird still verworfen;
   ein `id_token` wird abgelehnt. Telemetrie ohne Token wird
   ebenfalls still verworfen, die Berechnung läuft weiter.
   nginx ratenbegrenzt und reicht den
   `Authorization`-Header unverändert durch.
7. **TLS:** `step-ca` läuft als eigener Container mit
   JWK-Provisioner ohne ACME. Leaf-Zertifikate leben etwa
   24 h und werden per
   `step ca renew --daemon --exec "nginx -s reload"` im
   `webui`-Container erneuert. nginx bleibt Terminator; die
   CA-Root ist öffentlich, der CA-Key ist gitignored.
8. **Datenmodell:** `calculations.owner_sub` ist der
   autoritative Subjekt-Claim, `owner_name` dient nur der
   Anzeige, `status` ist `done`, `error` oder `timeout`.
   Index: `(owner_sub, created_at DESC, id DESC)`. Es gibt
   keine `users`-Tabelle; Rauthy ist die Quelle der Wahrheit.
   Herrenlose Alt-Einträge gehen an `admin`.
   Schemaänderungen laufen über versionierte
   SQL-Migrationen (refinery mit vorhandenem
   tokio-postgres) in einem eigenen Migrationsschritt;
   `services/db/01-init.sh` schrumpft auf Extensions und
   Monitor-Rolle.
9. **Anzeige und Retention:** Ein eigener Nutzer sieht die
   neuesten 10 Einträge; `admin` sieht die Union der
   neuesten 10 je Nutzer, höchstens 30. Retention 10 gilt nur
   für die Rolle `user`; `admin` bleibt ungetrimmt (im
   Backend-Insert mit Advisory-Lock). Bei
   `GET /api/results/{id}` ist der eigene Eintrag immer
   sichtbar; fremde `done`- oder `error`-Einträge nur als
   `admin`, fremde `timeout`-Einträge nie. Jeder Fehlschlag
   antwortet mit derselben `404`, ohne die Existenz
   offenzulegen.
10. **Health:** `/healthz` und `/api/health` bleiben als
    Infrastruktur-Healthchecks unauthentifiziert. Das ist die
    dokumentierte Ausnahme zur AC-Formulierung.

## Begründung

Rauthy ist die Vertrauenswurzel für Browser- und
Service-Token. Weil jede empfangende Komponente Issuer,
Ablauf, eigene Audience und Token-Typ selbst prüft und das
Backend `owner=sub` serverseitig erzwingt, muss keine
Komponente dem Frontend oder einem durchgereichten Token
blind vertrauen. Der BFF hält die Session im Cookie und das
Access-Token im Speicher; die `step-ca` liefert die lokale
TLS-Verschlüsselung der einen Origin ohne externe
Abhängigkeit.

## Konsequenzen

### Positiv

- Ende-zu-Ende-Authentifizierung, auch zwischen Diensten.
- Rollen sind im Token sichtbar; die Historie ist je Nutzer
  getrennt.
- TLS läuft lokal über die eigene Dev-CA, ohne externe
  Abhängigkeiten.

### Negativ

- Rauthy ist eine `0.x`-Version und muss gepinnt werden.
- Es entsteht mehr Pflicht-Konfiguration; die Erneuerung der
  Zertifikate ist nötig.
- Interne Strecken bleiben Klartext-HTTP; dieses Restrisiko
  ist damit benannt, nicht behoben.

### Risiken

- Das reproduzierbare Seeding von Rauthy muss die Nutzer,
  Rollen und Clients zuverlässig anlegen.
- Für den Renewal-Daemon werden Credentials des
  JWK-Provisioners benötigt.
- pg_otel- oder nginx-Telemetrie kann möglicherweise keine
  Auth-Header senden.
- Die `admin`-Sub ändert sich bei einem neuen
  Rauthy-Volume.
- Die Historie von `admin` wächst unbegrenzt.

## Alternativen

- **SPA mit Bearer-Token im Browser — verworfen:** XSS
  könnte den Token stehlen; Logout und Rotation im Browser
  wären nicht sicher zu steuern.
- **mTLS überall — verworfen:** Deutlich mehr Betrieb als
  `client_credentials`-JWT; Rauthy ist ohnehin die
  Trust Root.
- **Keycloak — verworfen:** Der Spike (`TASK-33.2`) zeigt
  477 MB, 17 s Start und lokal OIDC erst nach
  `sslRequired=NONE`.
- **Statische Tokens — verworfen:** Keine Rotation und
  keine Aufrufer-Identität.
- **Kanidm — verworfen:** Durch die Rauthy-Entscheidung
  (Entscheidung 1) verworfen.

## Referenzen

- [PDR-002](pdr-0002-auth-rollen-und-per-user-historie.md)
- PDR-001-Auszug und ADR-010 des Schwesterprojekts
  `Verteilter-Taschenrechner-Java` (Bus, 2026-12-14)
- Spike `TASK-33.2`
- `TASK-33`
