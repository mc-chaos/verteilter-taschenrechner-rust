# Verteilter Taschenrechner (Rust)

Praxisnahes Referenzprojekt für Spec-Driven Development, TDD und verteilte
Multi-Agent-Arbeit. Fachlich entsteht ein containerisierter Taschenrechner für
anonyme Nutzer mit REST nach außen, SOAP zwischen Frontend und Backend,
PostgreSQL, Redis Streams und OpenTelemetry.

## Zweck

Das Projekt verbindet eine kleine Dezimalrechen-Domäne mit mehreren
abgegrenzten Diensten, einer statischen WebUI und nachvollziehbaren
Governance-Regeln. Die verbindliche fachliche Quelle für Implementierungsrollen
ist [docs/SPECS.md](docs/SPECS.md); sie beschreibt den Vertrag ohne Rückgriff
auf das Referenzprojekt.

## Voraussetzungen

- Git mit Worktree-Unterstützung
- Bash 4 oder neuer für Hooks und Shell-Werkzeuge
- Rootless Podman und `podman-compose` für den Container-Stack
- `backlog`-CLI für Aufgabenverwaltung
- Die Rust-Toolchain wird ausschließlich im Container über
  `scripts/cargo.sh` ausgeführt; auf dem Host ist Rust nicht erforderlich und
  wird nicht installiert.

## Setup
**WICHTIG** diese Schritte **UNBEDINGT** und in genau dieser Reihenfolge abarbeiten!

1. Lies 'docs/project-start.md' vollständig und handel danach!
+. Repository lokal bereitstellen. Ein Remote ist für den Projektworkflow vorgesehen.
   Es soll auf Github ein öffentliches Repository erstellt werden und nach jedem
   Meilenstein / Epic ein upload via Pull-Request erfolgen. Die Annahme des PR
   darf durch dieses Projekt via gh CLI erfolgen.
+. Initialisierung von backlog.md im git-root-Verzeichnis
   Ab diesem Zeitpunkt git: **Kein Task/Keine Aufgabe/Keine Tätigkeit** ohne 
   ein backlog.md ticket! Es wir mit feature-braches in git worktrees
   gearbeitet und die backlog ticket id als Bezeichner genutzt!
    ```bash
    backlog init
    ```
   
+. Hooks installieren:

    ```bash
    bash .githooks/autohook.sh install
    ```

+. Lokale Konfiguration wird aus `config/env-template` abgeleitet und als
    `config/local-secrets.conf` ausschließlich lokal gehalten. Keine Secrets
    committen.
+. Language Server installieren (projektlokal):

    ```bash
    npm install
    ```

    Der Befehl installiert die Server aus `package.json` in `node_modules/`;
    `opencode.jsonc` startet sie per `npx --no-install`. Die Binaries
    `marksman` und `rust-analyzer` werden nicht über npm bezogen und müssen
    manuell nach `.tools/` gelegt werden; Beschaffung und Aufruf stehen in
    [docs/tools.md](docs/tools.md).
+. Projektbasis prüfen:

    ```bash
    scripts/doctor.sh
    ```

The `calc-backend` service is implemented. It provides the SOAP 1.1 endpoint
and WSDL, accepts calculations for asynchronous processing, stores results in
PostgreSQL, and publishes them through Redis Streams.

## Nutzung

Die WebUI in `services/webui/` wird von Nginx ausgeliefert; nach dem Start
des Stacks mit `scripts/stack-up.sh` ist sie unter
`http://localhost:8080` erreichbar (Standardwert des konfigurierten
`WEBUI_PORT` aus `config/local-secrets.conf`). Sie sendet zwei
Dezimaloperanden und einen Operator und zeigt im Verlauf die zehn letzten
Berechnungen.

Vorgeschriebene Cargo-Befehle laufen später ausschließlich durch den
Toolchain-Wrapper, beispielsweise:

```bash
scripts/cargo.sh test --workspace
```

## Projektstruktur

| Pfad | Inhalt |
|---|---|
| `crates/calc-core/` | Dezimaldomäne, Validierung, SOAP-Protokoll und OTel-Helfer |
| `services/backend/` | SOAP-Server, Worker, Datenbank- und Redis-Zugriff (Containerfile) |
| `services/frontend/` | REST, SOAP-Client, Verlauf und OTLP-Gateway (Containerfile) |
| `services/webui/` | Statische HTML-, CSS- und JavaScript-WebUI mit Nginx |
| `services/db/` | PostgreSQL 16.6 mit `pg_otel` (Containerfile) und DB-Initialisierung (`01-init.sh`) |
| `services/otel/` | OpenTelemetry-Collector-Konfiguration mit versioniertem Runtime-Overlay (`${env:…}`-Platzhalter) |
| `tests/` | Eigenständiges Test-Workspace; Testdateien gehören dem Prover |
| `docs/` | Spezifikation, Architektur, Tests, Governance und weitere Themen. **ALLES in Englischer Sprache |
| `worktrees/` | Lokale Task-Worktrees, nicht versioniert |
| `AGENTS.md` | Verbindliche Regeln für Agenten und Mitwirkende. **ALLES in Englischer Sprache |
| `README.md` | Projekt-Beschreibung. **ALLES in Englischer Sprache |

Die Details zur Workspace-Aufteilung stehen in
[docs/SPECS.md](docs/SPECS.md#11-rust-stack).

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
[Workflow](docs/workflow.md).

Changelog: **[CHANGELOG.md](CHANGELOG.md)**.

## Mitwirken

**Jede Änderung** gehört zu einem Task **UND** Feature-Branch **und** Git-Worktree unter
`worktrees/`. Nach grünen Gates wird `main` ausschließlich lokal mit
`git merge --no-ff` aktualisiert.
Die Gate-Kette lautet Test → Judge → Devil → Review → Dokumentation → Merge. Siehe auch [Workflow](docs/workflow.md).
Nach grünem Review bringt der `chronicler` `CHANGELOG.md`, `README.md` und
die betroffenen `docs/*.md` auf den Stand. Verbindliche Einzelheiten stehen
in [AGENTS.md](AGENTS.md) und [docs/workflow.md](docs/workflow.md).

## Versionierung

Das Projekt folgt Semantic Versioning. Versionsquelle ist die erste vorhandene
Datei aus `Cargo.toml` (`[package].version`), `pyproject.toml`, `package.json`
und `VERSION`. Tags verwenden `vX.Y.Z`; Änderungen werden nach Keep a Changelog
in [CHANGELOG.md](CHANGELOG.md) dokumentiert.
