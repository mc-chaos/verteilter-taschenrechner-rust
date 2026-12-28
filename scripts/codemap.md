# scripts/

## Responsibility

Werkzeuge für den lokalen Betrieb des Projekts auf dem Host: gepinnte
Rust-Toolchain im Container, Start und Abbau des Podman-Compose-Stacks,
Qualitätsprüfungen für Markdown und Projektbasis, E2E- und Robot-Lauf.
Alle Skripte laufen innerhalb der Git-Wurzel und halten temporäre Daten
und Caches unterhalb davon (`tmp/`), nie im System-Temp oder in `$HOME`.

## Design

Jedes Skript trägt nach dem Shebang die Pflicht-Header
`# Linting:`, `# Testing:` und `# Frameworks:` und setzt
`set -euo pipefail`. Gemeinsame Muster:

- Pfadauflösung über `git rev-parse --show-toplevel`; Stack-Skripte
  ermitteln zusätzlich den Haupt-Checkout über `--git-common-dir`, weil
  Worktrees ihren `tmp/`- und Sperrbereich teilen.
- `TMPDIR` wird projektlokal gesetzt.
- Fail-fast mit deutschen Fehlermeldungen und englischen Bezeichnern.
- `--help`/`-h` mit `usage()` in jedem Skript; unbekannte Optionen
  enden mit Exit 2.

Gruppiert nach Zweck:

- **Container-Rust-Toolchain:** `cargo.sh` – einziger cargo-Aufruf,
  gepinntes Image `localhost/calc-rust-toolchain:1.100.1`
  (überschreibbar per `RUST_TOOLCHAIN_IMAGE`), `--userns=keep-id`,
  Mount mit `:Z`, `CARGO_HOME` und Zielverzeichnis unter der Wurzel.
- **Stack-Steuerung:** `stack-up.sh` (Secrets erzeugen/prüfen,
  Compose validieren, Stack bauen, optional `--bootstrap` für Rauthy,
  auf `/api/health` warten, DB-Zustand und Monitor-Login prüfen),
  `stack-down.sh` (Abbau, optional `--volumes`, Worktree-fest über
  den Haupt-Checkout), `reload-otel-collector.sh` (Konfiguration im
  laufenden Container validieren, dann SIGHUP),
  `toggle-otel-debug.sh` (Debug-Exporter `otlphttp/otel_mcp`
  an/aus/Status, ruft bei laufendem Collector den Reload).
- **Qualitätsprüfungen:** `check-markdownlint.sh` (Baseline als
  Obergrenze, `backlog/` und `.agents/` ausgenommen),
  `check-relative-links.py` (relative Links und Anker in versionierten
  Markdown-Dateien), `normalize-markdown.sh` (Einrückung auf
  EditorConfig-Regel glätten, Codeblöcke unangetastet),
  `doctor.sh` (Git-Wurzel, Konfiguration, Hooks, Backlog, Lockdatei,
  Toolchain, optionale Werkzeuge; nur echte Fehler setzen Exit 1).
- **E2E:** `run-e2e.sh` – räumt den Stack mit Volumes ab, baut ihn auf,
  wartet auf gesunde WebUI und Collector, führt Playwright auf dem Host
  aus und baut danach ab (EXIT-Trap, `--keep-up` überspringt das).
- **Robot-Auth:** `run-robot.sh` – gleicher Stack-Aufbau mit
  `--bootstrap` und Rauthy-Seeding, installiert Robot projektlokal
  (`tmp/robot-venv`, `tmp/robot-browsers`) und führt `tests/robot/`
  aus; `ROBOT_BASE_URL` und `ROBOT_CA_CERT` kommen aus dem Skript.

## Flow

- `run-e2e.sh`/`run-robot.sh` → `stack-up.sh`/`stack-down.sh` →
  `podman-compose` → Container von WebUI, DB, Redis, Collector. Danach
  Playwright gegen `E2E_BASE_URL` bzw. Robot gegen `ROBOT_BASE_URL`
  (Port aus `config/local-secrets.conf`).
- `stack-up.sh` liest `config/local-secrets.conf` in die Umgebung,
  validiert `podman-compose.yml` mit `config -q` und startet erst dann.
  Mit `--bootstrap` ruft es nach Rauthy-Start
  `rauthy-bootstrap.sh --via-compose` auf, bevor Admin-Sub und
  Migration laufen. Bei aktivem Debug-Exporter setzt es die Pasta-Option
  `--map-host-loopback`.
- `toggle-otel-debug.sh` ändert genau eine markierte Zeile in
  `services/otel/otel-collector-config.yaml`, validiert mit yamllint
  und rollt bei Fehler aus einem Backup zurück; danach
  `reload-otel-collector.sh`.
- `cargo.sh` übergibt alle Argumente unverändert an cargo im Container
  und reicht den Exit-Status durch.
- `check-markdownlint.sh` und `check-relative-links.py` sammeln die
  Dateien per `git ls-files -z -- '*.md'` und werten ihre Ausgabe aus.
  `normalize-markdown.sh` verarbeitet Argumente oder denselben Bestand,
  ohne `backlog/` und `.agents/`.
- `doctor.sh` prüft Abschnitt für Abschnitt, zählt Fehler und
  Warnungen getrennt und endet erst nach der Zusammenfassung.

## Integration

Aufrufer:

- **AGENTS.md-Prüfkette (vor jedem Merge):** `cargo.sh` (fmt, clippy,
  test, test der Testumgebung), `doctor.sh`; dazu shellcheck,
  yamllint und `bats tests/unit`.
- **Hooks:** `.githooks/hooks/pre-commit/010-lint-and-format` ruft
  `scripts/cargo.sh fmt` und `clippy` auf, wenn `cargo.sh` vorhanden
  ist. Der Rollen-Hook `060-role-write-scope` ordnet `scripts/` der
  Rolle `warden` zu.
- **CI:** `.github/workflows/ci.yml` ruft `check-markdownlint.sh`,
  `check-relative-links.py`, die cargo-Prüfungen und `doctor.sh` auf;
  der Job `robot-auth` startet `run-robot.sh`. Die Playwright-E2E-Suite
  ist dort nicht abgebildet.
- **Mensch/Agent:** `stack-up.sh`, `stack-down.sh`, `run-e2e.sh`,
  `run-robot.sh`, `toggle-otel-debug.sh`, `reload-otel-collector.sh`
  und `normalize-markdown.sh` werden manuell gestartet; README, docs
  und SPECS verweisen auf sie.
- **Zusammenarbeit:** `run-e2e.sh` und `run-robot.sh` nutzen
  `stack-up.sh`/`stack-down.sh`; `stack-up.sh --bootstrap` nutzt
  `rauthy-bootstrap.sh`; `toggle-otel-debug.sh` nutzt
  `reload-otel-collector.sh`; `doctor.sh` prüft `cargo.sh`;
  `stack-up.sh` erzeugt und liest `config/local-secrets.conf`.
- **Tests:** `tests/unit/*.bats` prüfen die Skripte mit Stubs
  (`stack_up`, `run_e2e`, `check_markdownlint`, `check_relative_links`);
  `tests/robot/` prüft die Auth-Abnahme gegen den laufenden Stack.
