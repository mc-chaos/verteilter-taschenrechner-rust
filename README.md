# Verteilter Taschenrechner (Rust)

Praxisnahes Referenzprojekt für Spec-Driven Development, TDD und verteilte
Multi-Agent-Arbeit. Fachlich entsteht ein containerisierter Taschenrechner für
Nutzer mit Anmeldung (M11), REST nach außen, PostgreSQL, Redis Streams und
OpenTelemetry. Das Frontend sendet Berechnungsaufträge per gRPC an das Backend.
Der Backend-SOAP-Endpunkt mit WSDL bleibt bestehen, wird vom Frontend aber
nicht mehr verwendet.

## Zweck

Das Projekt verbindet eine kleine Dezimalrechen-Domäne mit mehreren
abgegrenzten Diensten, einer statischen WebUI und nachvollziehbaren
Governance-Regeln. Die verbindliche fachliche Quelle für Implementierungsrollen
ist [docs/SPECS.md](docs/SPECS.md); sie beschreibt den Vertrag ohne Rückgriff
auf das Referenzprojekt.

## Voraussetzungen

- Git mit Worktree-Unterstützung
- Bash 4.4 oder neuer für Hooks und Shell-Werkzeuge
- Rootless Podman und `podman-compose` für den Container-Stack
- `backlog`-CLI für Aufgabenverwaltung
- Die Rust-Toolchain wird ausschließlich im Container über
  `scripts/cargo.sh` ausgeführt; auf dem Host ist Rust nicht erforderlich und
  wird nicht installiert.

## Setup

**WICHTIG**: Diese Schritte **UNBEDINGT** und in genau dieser Reihenfolge
abarbeiten!

1. Lies [docs/project-start.md](docs/project-start.md) vollständig und
   handle danach.
2. Repository lokal bereitstellen. Der Remote heißt `upstream`
   (`mc-chaos/verteilter-taschenrechner-rust`). Die Integration nach
   `main` erfolgt lokal mit `git merge --no-ff` nach grünen Gates;
   die Veröffentlichung nach GitHub läuft per Feature-Branch und
   Pull Request gegen `main`, nie per Direkt-Push auf `main`
   (siehe [docs/workflow.md](docs/workflow.md)).
3. Initialisierung von `backlog.md` im Git-Wurzelverzeichnis. Ab diesem
   Zeitpunkt gilt: **keine Aufgabe ohne Backlog-Ticket.** Gearbeitet wird
   mit Feature-Branches in Git-Worktrees; die Backlog-Ticket-ID dient als
   Bezeichner.

   ```bash
   backlog init
   ```

4. Hooks installieren:

   ```bash
   bash .githooks/autohook.sh install
   ```

5. Lokale Konfiguration wird aus `config/env-template` abgeleitet und als
   `config/local-secrets.conf` ausschließlich lokal gehalten. Keine
   Secrets committen. Die Beispiel-Umgebungsdatei im Wurzelverzeichnis
   zeigt die benötigten Variablen als Beispiel; maßgeblich bleibt
   `config/env-template` → `config/local-secrets.conf`.
6. Language Server installieren (projektlokal):

   ```bash
   npm install
   ```

   Der Befehl installiert die Server aus `package.json` in
   `node_modules/`; `opencode.jsonc` startet sie per `npx --no-install`.
   Die Binaries `marksman` und `rust-analyzer` werden nicht über npm
   bezogen und müssen manuell nach `.tools/` gelegt werden; Beschaffung
   und Aufruf stehen in [docs/tools.md](docs/tools.md).
7. Projektbasis prüfen:

   ```bash
   scripts/doctor.sh
   ```

`calc-backend` stellt den SOAP-1.1-Endpunkt mit WSDL und den gRPC-Dienst
`calculator.v1.CalculatorService` bereit. Das Frontend nutzt gRPC über h2c für
Berechnungsaufträge; die asynchrone Verarbeitung speichert Ergebnisse in
PostgreSQL und veröffentlicht sie über Redis Streams. Der gRPC-Dienst lauscht
standardmäßig auf Port `50051`, der nicht an den Host gebunden ist. Der
Frontend-Client sendet `traceparent` als gRPC-Metadatum; der Backend-gRPC-
Handler übernimmt dieses Metadatum derzeit nicht in den Worker-Kontext.
REST-Fehler bei gRPC-Transportproblemen behalten aus Kompatibilitätsgründen
das bisherige SOAP-Präfix. Compose setzt `BACKEND_GRPC_URL`, während die
Frontend-Konfiguration derzeit nur `backend_grpc_url` liest; deshalb greift
aktuell der eingebaute Standardwert `http://backend:50051`.

## Nutzung

Die WebUI in `services/webui/` wird von Nginx ausgeliefert; nach dem Start
des Stacks ist sie unter `https://localhost:8140` erreichbar (konfigurierter
`WEBUI_PORT` aus `config/local-secrets.conf`, Standard `8140`). Der Browser
erhält ein Zertifikat der lokalen Dev-CA (`step-ca`); dessen Root muss im
Browser beziehungsweise Betriebssystem vertraut werden. Rechnen und Verlauf
setzen eine Anmeldung voraus; angezeigt werden je nach Rolle die eigenen
beziehungsweise — als `admin` — fremden Einträge.

### Login und Authentifizierung (M11)

- Einzige Login-Seite ist die Rauthy-Seite auf derselben Origin
  (`https://localhost:8140/auth/v1/`); die WebUI hat kein eigenes
  Login-Formular. Das Frontend (BFF) führt den Login aus und hält die
  Session in einem `HttpOnly`/`Secure`/`SameSite`-Cookie.
- Antworten der IdP-Seite unter `/auth/v1/` behalten die
  CSP von Rauthy; die strengere WebUI-CSP gilt nur für
  die statische Auslieferung und die BFF-/API-Pfade.
  Auch die OTLP-Pfade verlangen eine Session und
  antworten anonym mit `401`.
- Testnutzer: `admin` (Rolle `admin`), `user1` und `user2` (Rolle
  `user`). Die Passwörter stehen nur in `config/local-secrets.conf`
  und werden hier nicht genannt.
- Startablauf: `scripts/stack-up.sh` startet den Stack inklusive
  `step-ca`, `rauthy` und dem einmaligen `migrate`-Dienst; der
  `webui`-Entrypoint stellt das TLS-Leaf-Zertifikat (SANs
  `localhost` und `webui`) aus der `step-ca`
  aus und erneuert es laufend (CA-Root liegt im `nginx_certs`-Volume,
  der CA-Schlüssel nie im Repository). Mit `--bootstrap` führt
  `stack-up.sh` nach der Rauthy-Bereitschaft `rauthy-bootstrap.sh`
  über Compose aus und legt Rollen, Nutzer und OIDC-Clients idempotent
  an. Ohne diese Option bleibt der Bootstrap ein separater Schritt;
  Details:
  [docs/adr-0002-auth-idp-tls.md](docs/adr-0002-auth-idp-tls.md) und
  [docs/fine-concept-auth.md](docs/fine-concept-auth.md).

Vorgeschriebene Cargo-Befehle laufen später ausschließlich durch den
Toolchain-Wrapper, beispielsweise:

```bash
scripts/cargo.sh test --workspace
```

## Projektstruktur

| Pfad | Inhalt |
|---|---|
| `crates/calc-core/` | Dezimaldomäne, Validierung, SOAP-Protokoll und OTel-Helfer |
| `services/backend/` | SOAP/gRPC, Worker, Datenbank/Redis; Builder mit `protoc` |
| `services/frontend/` | REST, gRPC-Client, Verlauf und OTLP-Gateway (Containerfile mit `protoc` im Builder) |
| `proto/calculator.proto` | Protobuf-Vertrag des Backend-gRPC-Dienstes |
| `services/webui/` | Statische WebUI mit Nginx, TLS auf `8140` |
| `services/db/` | PostgreSQL 16.6, `pg_otel`, Init, Rollen, Migrationen |
| `services/otel/` | OpenTelemetry-Collector-Konfiguration mit versioniertem Runtime-Overlay (`${env:…}`-Platzhalter) |
| `tests/` | Rust-Integrationstests, Playwright-E2E, Robot-Auth und Bats |
| `docs/` | Spezifikation, Architektur, Tests, Governance und weitere Themen |
| `worktrees/` | Lokale Task-Worktrees, nicht versioniert |
| `AGENTS.md` | Verbindliche Regeln für Agenten und Mitwirkende |
| `README.md` | Projekt-Beschreibung |

Die Details zur Workspace-Aufteilung stehen in
[docs/SPECS.md](docs/SPECS.md#11-rust-stack).

## Tests

Die Testebenen und ihre Zuständigkeiten sind in
[docs/testing.md](docs/testing.md) beschrieben. Die Robot-Framework-
Akzeptanzsuite prüft den Authentifizierungsablauf gegen den Compose-Stack.
Lokal startet sie mit:

```bash
bash scripts/run-robot.sh
```

Der Runner räumt den Stack samt Volumes auf, startet ihn mit
`stack-up.sh --bootstrap`, führt `tests/robot/` aus und baut ihn danach
wieder ab. `--keep-up` lässt Stack und Volumes für die Fehlersuche stehen.
Benötigt werden Rootless Podman, `podman-compose`, Python mit `venv` und
Node.js ab Version 18. Die vier Zugangsdaten für `user1` und `user2` kommen
aus `config/local-secrets.conf`; fehlende Werte führen zum Fehlschlag statt
zu einem übersprungenen Test.

GitHub CI führt diese Auth-Suite im separaten Job `robot-auth` aus.
Die Playwright-E2E-Suite bleibt davon getrennt und läuft nicht in CI.

## Dokumentation

Doku-Einstieg: **[docs/index.md](docs/index.md)**.

Anker-Kette: [README.md](README.md) → [docs/index.md](docs/index.md) →
[docs/PROJECT.md](docs/PROJECT.md).

Wichtige Themen:
[Spezifikation](docs/SPECS.md) ·
[Architektur](docs/architecture.md) ·
[Sicherheit](docs/security.md) ·
[Tests](docs/testing.md) ·
[Qualität](docs/quality.md) ·
[Agenten](docs/agents.md) ·
[Kommunikation](docs/communication.md) ·
[Skill-Review](docs/skills-review.md) ·
[Workflow](docs/workflow.md) ·
[Abnahme M10](docs/abnahme.md).

Das Dokumentationspaket zur M10-Abnahme (AC4) liegt unter
[docs/concept.md](docs/concept.md) mit ADR/PDR, Diagrammen,
Security-Architektur und Threat-Model; Einstieg ist
[docs/index.md](docs/index.md#dokumentationspaket-m10-ac4).

Findings-Inventar (AC5): **[docs/findings.md](docs/findings.md)**.

Changelog: **[CHANGELOG.md](CHANGELOG.md)**.

Security Policy: **[SECURITY.md](SECURITY.md)**.

## Mitwirken

**Jede Änderung** gehört zu einem Task **UND** Feature-Branch **und**
Git-Worktree unter `worktrees/`. Nach grünen Gates wird `main` lokal
mit `git merge --no-ff` aktualisiert; die Veröffentlichung nach
GitHub erfolgt per Feature-Branch und Pull Request gegen `main`
(Remote `upstream`), nie per Direkt-Push auf `main`.
Die Gate-Kette lautet Test → Judge → Devil → Review → Dokumentation →
Merge. Siehe auch [Workflow](docs/workflow.md).
Nach grünem Review bringt der `chronicler` `CHANGELOG.md`, `README.md` und
die betroffenen `docs/*.md` auf den Stand. Verbindliche Einzelheiten stehen
in [AGENTS.md](AGENTS.md) und [docs/workflow.md](docs/workflow.md).

Der GitHub-Workflow spiegelt die Pflichtprüfungen
vor dem Merge. Zusätzlich enthält sein `lint`-Job
Markdown-Lint (gegen die im Skript gesetzte
Baseline von 0 Befunden; Ist-Befund 0) und die Prüfung
relativer Links. Diese beiden Zusatzprüfungen stehen
nicht in der Pflichtbefehlsliste und sind lokal keine
Pflichtbefehle vor dem Merge, sondern nur manuell
ausführbar. Details stehen in
[docs/quality.md](docs/quality.md#github-ci); der
Workflow läuft auf GitHub bei Push und Pull Request
(Remote `upstream`) und ersetzt die lokalen Gates nicht.
Zusätzlich läuft dort die Robot-Auth-Abnahme; Playwright-E2E
ist bewusst nicht Teil des Workflows.

## Versionierung

Das Projekt folgt Semantic Versioning. Versionsquelle ist die erste vorhandene
Datei aus `Cargo.toml` (`[package].version`), `pyproject.toml`, `package.json`
und `VERSION`. Tags verwenden `vX.Y.Z`; Änderungen werden nach Keep a Changelog
in [CHANGELOG.md](CHANGELOG.md) dokumentiert.
