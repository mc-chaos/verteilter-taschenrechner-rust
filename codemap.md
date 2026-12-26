# Verteilter Taschenrechner (Rust) – Repository Atlas

## Responsibility

Referenzprojekt eines verteilten Taschenrechners: ein Rust-Domänenkern,
zwei Rust-Dienste (gRPC-/SOAP-Backend, REST-Frontend), eine statische WebUI
hinter Nginx, PostgreSQL als Speicher, Redis als Ergebnis-Broker und ein
OTel-Collector für Traces, Metriken und Logs. `podman-compose.yml`
startet den Stack lokal; CI läuft auf GitHub (Lint, Unit, Rust,
Secret-Scan, Robot-Auth).

## Design

- Rust-Workspace (`Cargo.toml`, `resolver = "2"`): geteilter Kern in
  `crates/calc-core`, Dienste in `services/backend` und
  `services/frontend`; die Wurzel-Crate `src/` ist bewusst leer.
- Hexagonale Schichtung in den Diensten (Ports/Adapter); Nginx dient als
  Reverse Proxy und Browser-Telemetrie-Gateway.
- Konfiguration ausschließlich über Umgebungsvariablen aus
  `config/env-template`; Secrets liegen nur lokal in
  `local-secrets.conf` (gitignored).
- Qualität über Git-Hooks, Rollen-Hook, Podman-gepinnte Rust-Toolchain
  (`scripts/cargo.sh`), Bats-Tests und Markdown-/Link-Prüfungen.

## Flow

- Browser → `services/webui` (Nginx, Host-Port) → `services/frontend`
  (REST) → `services/backend` (gRPC, h2c Port 50051) →
  `crates/calc-core` (Rechnen) → PostgreSQL (`services/db`) und Redis (`mq`).
- Telemetrie: alle Dienste → `services/otel` (OTLP) → `oteltui`.
- Prozess: Task in `backlog/` → Worktree/Branch → Gates →
  `git merge --no-ff` nach `main`.

## Integration

Wurzeldateien: `Cargo.toml`/`Cargo.lock` (Workspace),
`podman-compose.yml` (Stack), `AGENTS.md` (Projektregeln, Single Source
of Truth), `README.md`, `SECURITY.md`, `CHANGELOG.md`, `CLAUDE.md`,
`opencode.jsonc` (OpenCode-Konfiguration), `package.json`.

Directories ohne eigene Codemap:

- `tests/` – eigene Test-Crate (`tests/Cargo.toml`), Integrationstests
  der Dienste und des Kerns, `tests/e2e/` (Playwright),
  `tests/robot/` (Robot-Framework) und `tests/unit/` (Bats).
- `docs/` – Architektur, Spezifikation, ADRs, Threat-Model, Abnahme.
- `backlog/` – Aufgabenverwaltung (Epics, Stories, Tasks, Gate-Voten).
- `.githooks/`, `.github/` – Hooks und CI-Workflows (GitHub Actions).

## Repository Directory Map

| Directory | Responsibility | Link |
|-----------|----------------|------|
| `crates/` | Workspace-Bibliotheken (calc-core) | [Map](crates/codemap.md) |
| `services/` | Laufzeit-Dienste | [Map](services/codemap.md) |
| `scripts/` | Host-Werkzeuge (Toolchain, Stack) | [Map](scripts/codemap.md) |
| `config/` | Env-Vorlage und lokale Secrets | [Map](config/codemap.md) |
| `src/` | Wurzel-Crate als Workspace-Anker | [Map](src/codemap.md) |

Untergeordnete Karten: `services/backend/`, `services/frontend/`,
`services/webui/`, `services/db/`, `services/otel/`,
`crates/calc-core/` – jeweils mit eigener `codemap.md` im Ordner.
