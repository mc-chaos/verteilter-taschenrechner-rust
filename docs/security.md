# Sicherheit

[README.md](../README.md) → [docs/index.md](index.md) → **security.md**

Verbindliche Sicherheitsregeln für Projekt und Laufzeit.
Rückverweis: [AGENTS.md](../AGENTS.md).

## Exposition und Netzsegmentierung

- Einziger Host-Port ist die WebUI auf Loopback
  (`WEBUI_PORT` aus `config/local-secrets.conf`, Standard `8140`):
  `https://localhost:8140` im Standardfall. Nginx terminiert TLS
  mit einem Zertifikat der `step-ca`-Dev-CA (SANs
  `localhost` und `webui`); der CA-Schlüssel
  liegt nur im CA-Volume, nie im Repository.
- `edge_net` enthält ausschließlich `webui` und `frontend`.
- `core_net` enthält `frontend`, `backend`, `db`, `mq`, `otel-collector` und
  `oteltui`.
- `auth_net` (intern, ohne Host-Port) enthält `rauthy`, `step-ca`,
  `webui`, `frontend`, `backend` und `otel-collector`. Über Nginx
  sind nur die OIDC-Endpunkte und die Login-UI von Rauthy
  erreichbar; Rauthy-Admin-Pfade antworten mit `403`.
- `metrics_net` (intern, `172.30.77.0/24`) enthält nur `webui` und
  `otel-collector`; es hat keinen Host-Port. Vorgesehen ist darüber der
  `stub_status`-Scrape des Collectors, erzwungen ist diese exklusive
  Nutzung nicht: Der Collector bindet OTLP (4317/4318), den Healthcheck
  (13133) und die Prometheus-Metriken (8888) auf `0.0.0.0`, und Nginx
  schützt `/nginx_status` nur per `allow`/`deny` auf das Subnetz.
- Frontend, Backend, Datenbank, Redis, Collector, `rauthy` und
  `step-ca` sind nicht direkt vom Host erreichbar.
- Nginx gibt nur API-, Auth- und exakt definierte OTLP-Routen frei.
  Nicht erlaubte `/otel/`-Pfade liefern `404`.
- Interne Strecken zwischen Diensten sind überwiegend Klartext-HTTP
  (z. B. `proxy_pass http://frontend:8000` in Nginx; der
  PostgreSQL-Receiver des Collectors nutzt `tls.insecure: true`).
  Das ist ein benanntes Restrisiko, keine behobene Lücke
  (TASK-54.1.1 F-02).

## Authentifizierung und Autorisierung (M11)

- Die einzige Login-Seite ist die Rauthy-Seite; Rollen (`admin`,
  `user`) und Nutzer (`admin`, `user1`, `user2`) führt allein
  Rauthy. Passwörter stehen nur in `config/local-secrets.conf`.
- Das Frontend (BFF) hält die Session in einem
  `HttpOnly`/`Secure`/`SameSite`-Cookie; das Access-Token bleibt
  nur im Speicher, nie im `localStorage`.
- Jede Komponente prüft Tokens selbst (`iss`, `exp`, eigene
  `aud`, `typ` `at+jwt`); ein `id_token` wird nie als
  Bearer-Token akzeptiert. Das Backend erzwingt `owner=sub`
  serverseitig und vertraut keinem vom Client gesetzten
  Eigentümer.
- Beim Einzelabruf antwortet jeder Fehlschlag einheitlich mit
  `404`, ohne die Existenz fremder Einträge offenzulegen;
  fremde `timeout`-Einträge sind auch für `admin` nicht lesbar.
- Health-Ausnahmen ohne Anmeldung bleiben nur `/healthz` und
  `/api/health`. Die OTLP-Pfade (`/otel/v1/traces`,
  `/otel/v1/metrics`, `/otel/v1/logs`) verlangen eine
  Session und antworten anonym mit `401` samt Bearer-Challenge
  (TASK-57.2.1 B-003). Nginx reicht den `Authorization`-Header nur
  durch; die OTLP-Receiver des Collectors prüfen
  Produzenten-Tokens per OIDC (Audience `otlp-collector`) und
  verwerfen ungültige Telemetrie, während die Berechnung weiterläuft
  (TASK-54.1.1 F-10, TASK-55.2.1).
- `OIDC_REDIRECT_URI` und
  `OIDC_POST_LOGOUT_REDIRECT_URI` sind Pflichtwerte ohne
  `8140`-Default; fehlt einer, startet die BFF-Konfiguration
  nicht statt still auf `localhost:8140` zu zeigen.
- Die WebUI-CSP wird in Nginx je Location gesetzt. Antworten
  der proxied IdP-Seite unter `/auth/v1/` behalten die CSP
  von Rauthy; dort ergänzt Nginx nur die fehlende
  `Permissions-Policy`. Zwei CSP-Header würden die
  Schnittmenge erzwingen und Rauthys Bootstrap brechen.

### IdP-Allowlist von nginx

Nginx reicht unter `/auth/v1/` nur die in
`services/webui/nginx.conf` über `$rauthy_path_allowed`
freigegebenen Rauthy-Pfade an den IdP durch; alles andere
antwortet mit `403`, die Admin-Pfade von Rauthy ebenfalls.
Die Bewertung der Pfade für Browser-Login und BFF ist gegen
den Rauthy-Quelltext und das Image `0.38.3` (v0.38.3)
verifiziert (TASK-33.16, geprüft am 15.12.2026):

| Bewertung | Pfade (unter `/auth/v1/`) | Begründung |
|---|---|---|
| Benötigt und erlaubt | `oidc/authorize` (samt `oidc/authorize/refresh`), `oidc/session`, `oidc/token`, `oidc/introspect`, `oidc/certs`, `oidc/logout`; `_app/*`, `assets/*`, `theme/{client_id}/{ts}`, `clients/{id}/favicon` und `clients/{id}/logo` (nur `GET`/`HEAD`), `pow`, `keep_alive`; `tos/latest`, `tos/accept`, `tos/deny`; `users/otp_start`, `users/otp_finish`, `users/otp_resend`, `users/webauthn_start`, `users/webauthn_finish` | Browser-Login und BFF |
| Nicht benötigt, entfernt | `oidc/userinfo`, `ping` | Für Browser-Login/BFF nicht erforderlich; nicht in der Allowlist-Map |
| Nicht für den Login benötigt, weiter erlaubt | `oidc/certs/{kid}` (optional), `health`, Index `/auth/v1/`, `.well-known/openid-configuration` | `health` bleibt wegen der Projekt-Skripte/Tests erlaubt, die `/auth/v1/health` über nginx nutzen; die übrigen Einträge stehen so in der Allowlist-Map in `services/webui/nginx.conf` |

Bewertung von `users/otp_resend` (ebenfalls TASK-33.16,
Rauthy v0.38.3):

- Kein Session-Check; Voraussetzung ist der 48-stellige
  Zufallscode aus `otp_start` mit 5-Minuten-TTL.
- Kein Rate-Limit in Rauthy; nginx hat an `/auth/v1/` kein
  `limit_req` (die Zonen gelten nur für `/api/` und OTLP).
- Bei geleaktem Code wäre die Folge eine Mail-Flut, kein
  Account-Takeover.
- Empfehlung: `otp_resend` erlaubt lassen und optional ein
  `limit_req` (z. B. `3r/m`) erwägen; umgesetzt ist das
  Limit nicht.

## Secrets und sensible Daten

- Keine Passwörter, Tokens, API-Keys, privaten Schlüssel oder rohen IP-Adressen
  ins Repository, in Dokumentation oder Logs schreiben.
- Versioniert wird ausschließlich `config/env-template` mit
  `<PLATZHALTER>`-Werten. Lokale Werte stehen nur in
  `config/local-secrets.conf`, die in `.gitignore` erfasst ist
  (Zeile 30, TASK-52.2.2). Beim Start über
  `scripts/stack-up.sh` werden die Werte in die Prozessumgebung geladen;
  Compose interpoliert sie per `${VAR:?…}` nur für die jeweils benötigten
  Schlüssel in die Dienste. Ein `env_file` wird nicht verwendet.
- Der Hook `.githooks/hooks/pre-commit/030-secret-scan` prüft den gestagten
  Diff und verwendet zuerst lokales gitleaks. Ist es nicht verfügbar, nutzt der
  Hook das gepinnte Podman-Image `ghcr.io/gitleaks/gitleaks:v8.30.1`, wenn
  Podman und das Image verfügbar und der Checkout kein Worktree sind. Sind
  Podman und das Image verfügbar, aber der Checkout ein Worktree, meldet der
  Hook ausdrücklich, dass der Podman-Pfad im Worktree nicht nutzbar ist, und
  verwendet den erweiterten Minimal-Fallback. Sind weder lokales gitleaks noch
  Podman mit dem Image verfügbar, meldet er das allgemein und verwendet
  ebenfalls den Fallback, ohne eine Worktree-spezifische Meldung. Der Fallback
  erkennt bekannte Schlüssel-/Token-Muster und einfache Secret-Zuweisungen; er
  ist keine vollständige Secret-Erkennung. Ein Fund blockiert den Commit.
  `.agents/**` ist nur im Minimal-Fallback ausgeschlossen; für die beiden
  gitleaks-Aufrufe enthält das Hook-Skript keinen eigenen Pfadausschluss.
- Logs enthalten keine Secrets oder unnötigen personenbezogenen Daten.

## Interner gRPC-Aufruf

Das Backend stellt gRPC über HTTP/2 mit h2c auf Port `50051` in den
Container-Netzen bereit; der Port ist nicht an den Host gebunden. Die
gRPC-Nachrichtengröße ist auf 64 KiB begrenzt. Der Dienst verlangt einen
Bearer-Token aus dem Token-Exchange (`typ=at+jwt`, `aud=backend`); ein fehlender
oder ungültiger Token ergibt `UNAUTHENTICATED`. Das Frontend sendet Aufträge
über diesen gRPC-Dienst. Der Backend-SOAP-Endpunkt mit WSDL bleibt zusätzlich
verfügbar; für dort verarbeitete XML-Anfragen müssen Parser weiterhin
`DOCTYPE` und externe Entitäten abweisen. TLS für interne Strecken ist eine
separate offene Entscheidung.

## Container-Härtung

- Container-Images sind gepinnt; `latest` ist unzulässig.
- WebUI, Frontend und Backend laufen non-root, mit schreibgeschütztem Root-
  Dateisystem, `/tmp` als `tmpfs`, verworfenen Capabilities und
  `no-new-privileges`.
- Collector läuft mit UID `10001`, schreibgeschütztem Dateisystem, ohne
  Capabilities und mit `no-new-privileges`. Ein `/tmp` als `tmpfs` fehlt;
  das ist ein offener Punkt (TASK-52.1.2 BF-04).
- `oteltui` läuft non-root, schreibgeschützt, mit `/tmp` als `tmpfs`, ohne
  Capabilities und mit `no-new-privileges`.
- Redis läuft schreibgeschützt mit `/tmp` als `tmpfs` und Passwortschutz.
- Datenbankdaten liegen in einem Named Volume; die Datenbank setzt nur
  `no-new-privileges` und kein `cap_drop: [ALL]`, weil der Root-Einstiegspunkt
  des `postgres`-Images `CHOWN`/`SETUID`/`SETGID` benötigt, um das
  Datenverzeichnis zu übernehmen und auf den `postgres`-Benutzer zu wechseln.
  `read_only`, `tmpfs` und `cap_drop` fehlen ebenfalls; das ist eine
  dokumentierte Ausnahme (TASK-52.1.2 BF-01, BF-02).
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

## Repository- und CI-Schutz (GitHub)

Verifiziert für das GitHub-Repository (TASK-52.2.2):

- Secret Scanning und Push Protection sind als Repository-Einstellung
  aktiv, ebenso CodeQL/Code Scanning und Dependabot-Alerts.
- GitHub Actions werden per Commit-SHA gepinnt (`sha_pinning_required`);
  bewegliche Tags sind unzulässig.
- `main` ist gegen Force-Push und Löschen geschützt; Merges laufen nur
  über Pull Requests mit Required Checks.
- Der lokale `pre-commit`-Hook blockiert direkte Commits auf `main`;
  Merge-Commits mit vorhandenem `MERGE_HEAD` bleiben erlaubt. Der
  `pre-push`-Hook blockiert zusätzlich direkte Pushes auf `main`.

## Vertiefung (M10, AC4)

- [security-architecture.md](security-architecture.md) —
  Vertrauensgrenzen und Schutzmechanismen je Schicht.
- [threat-model.md](threat-model.md) — Bedrohungen für alle
  Architektur-Bestandteile inklusive Restgrenzen.

## Sicherheitsbefunde

Sicherheitsbefunde werden im Task dokumentiert und vor dem Merge behoben. Bei
Unsicherheit wird die Arbeit blockiert und der Orchestrator informiert.
