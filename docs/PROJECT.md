# Projektübersicht: Verteilter Taschenrechner (Rust)

[README.md](../README.md) → [docs/index.md](index.md) → **PROJECT.md**

## Zweck

Dieses Projekt ist ein praxisnahes Referenz- und Testprojekt für
Multi-Agent-Orchestrierung mit Spezifikation, isolierten Git-Worktrees,
Spec-Driven Development und TDD. Fachlich entsteht ein verteilter Taschenrechner
für anonyme Nutzer, dessen Komponenten in getrennten Containern laufen.

## Ziele und Scope

- REST/JSON nach außen und gRPC zwischen Frontend und Backend.
- Asynchrone Berechnung mit PostgreSQL-Persistenz vor Redis-Stream-Publikation.
- Dezimalgenaue Berechnung, Null-Divisionsschutz und letzte zehn Einträge.
- WebUI mit Eingabe und Ergebnis oben sowie Verlauf unten.
- Durchgängige OpenTelemetry-Instrumentierung bis zur Infrastruktur.
- Container-Härtung und nur ein Loopback-Host-Port.
- Projektlokale Governance, Tests und reproduzierbare Toolchain.

Nicht-Ziele: Benutzerkonten, mandantenfähige Verläufe, freie Formelausdrücke,
Cloud- oder Kubernetes-Deployment.

Das Frontend verwendet den gRPC-Client für Berechnungsaufträge. Der
Backend-SOAP-Endpunkt mit WSDL bleibt zusätzlich bestehen, wird vom Frontend
aber nicht mehr verwendet.

Der GitHub-Actions-Workflow in `.github/workflows/ci.yml`
spiegelt die verbindlichen lokalen Prüfungen auf GitHub
(Remote `upstream`, `mc-chaos/verteilter-taschenrechner-rust`):
Er läuft bei Push und Pull Request und ersetzt die lokalen
Gates nicht; maßgeblich bleiben die lokalen Gates. Details
stehen in [quality.md](quality.md#github-ci).

## Erfolgskriterien

- Ein Integrationstest weist den vollständigen Rechenweg nach: `0.1 + 0.2`
  über WebUI, Nginx und REST, gRPC-Annahme mit `status="accepted"`,
  DB-Commit vor Redis-Publikation und Rückgabe des Ergebnisses `0.3` an die
  API. Der E2E-Test bestätigt den Ablauf durch die nutzerseitige Oberfläche.
- Für dieselbe `calculation_id` stimmen `operand_a`, `operator`, `operand_b`,
  `result` und `created_at` in der Berechnungsantwort und im Verlauf
  zeichengetreu überein.
- Ziel ist ein verteilter Trace, der Browser, Nginx, Frontend, gRPC-Aufruf,
  Backend und PostgreSQL verbindet; der Ergebnis-Consume soll über einen
  gespeicherten `traceparent`-Span-Link zugeordnet werden. Der aktuelle
  Backend-gRPC-Handler übernimmt das vom Frontend gesendete `traceparent`-
  Metadatum jedoch nicht in den Worker-Kontext; dieses Erfolgskriterium ist
  damit im aktuellen Quellstand nicht erfüllt. Die Health-Antwort weist
  `accepted_spans > 0` und `failed_spans == 0` aus.
- Alle Pflichtbefehle aus [quality.md](quality.md) und
  `scripts/doctor.sh` enden mit Exit-Code `0`.
- Der Compose-Stack erreicht `/api/health` mit `status="ok"` und
  `collector_healthy=true`. Nur `webui` veröffentlicht einen Host-Port, an
  Loopback auf `8080`.

## Milestones

**Dieses Dokument wird fortlaufend geführt.**

| Kennung | Meilenstein | Zieltermin | Status | Backlog-Task-ID |
|---|---|---|---|---|
| `M0` | create Skeleton | nicht festgelegt | abgeschlossen | TASK-1 |
| `M1` | Walking Skeleton | nicht festgelegt | abgeschlossen | TASK-2 |
| `M2` | Konzept und Anforderungs-Dokumentation | nicht festgelegt | abgeschlossen | TASK-3 |
| `M3` | Repository Infrastruktur | nicht festgelegt | abgeschlossen | TASK-4 |
| `M4` | crates/calc-core | nicht festgelegt | abgeschlossen | TASK-5 |
| `M5` | Services | nicht festgelegt | abgeschlossen | TASK-6 |
| `M6` | DB + MQ + otel-collector | nicht festgelegt | abgeschlossen | TASK-7 |
| `M7` | abnahme-Tests inkl. E2E-Observability Testing | nicht festgelegt | abgeschlossen | TASK-8 |
| `M8` | Dokumenation vollständig, geprüft und abgenommen | nicht festgelegt | abgeschlossen | TASK-9 |
| `M9` | Github CI funktioniert fehlerfrei¹ | nicht festgelegt | abgeschlossen | TASK-10 |
| `M10` | Abnahme durch einen Menschen | nicht festgelegt | abgeschlossen | TASK-11 |

¹ `M9` bezeichnet die abgeschlossene Vorbereitung des
GitHub-Actions-Workflows in `.github/workflows/ci.yml`.
Zum damaligen Abschluss war der Workflow inaktiv und nie
gelaufen; inzwischen liegt das Projekt auf GitHub (Remote
`upstream`; Pull Request #1 und #2 sind gemergt) und der
Workflow läuft bei Push und Pull Request. Er spiegelt nur
die lokalen Pflichtprüfungen — maßgeblich bleiben die
lokalen Gates (Details: [quality.md](quality.md#github-ci)).

Statuswerte sind `geplant`, `aktiv`, `abgeschlossen` oder `abgebrochen`;
maßgeblich ist der Status des jeweiligen Milestone-Tasks in `backlog/`.

`M10` ist abgeschlossen: `TASK-11.6.1` (AC6) ist durch
menschliche Freigabe erledigt, `TASK-11.7` (AC7,
Testlauf inkl. TraceID-Prüfung in der Otel-TUI) ist
`Done`, alle Findings sind geschlossen (`OFFEN` 0), und
`TASK-11` steht auf `Done`. Die Abnahme-Checkliste steht
in [abnahme.md](abnahme.md).

### M0-Abschluss

M0 („create Skeleton") ist abgeschlossen. Abgeschlossener Task: TASK-12
(Rust-Workspace-Skeleton), gemergt und auf `Done` gesetzt. Teststand zum
M0-Zeitpunkt: 48 Integrationstests grün; `scripts/doctor.sh` endet im
Haupt-Checkout mit Exit-Code 0. Der damalige offene Restpunkt ist
inzwischen erledigt: Alle vier Scaffold-Dateien sind versioniert –
`CLAUDE.md` in der Schreibhoheit der Rolle `governance`,
`.markdownlint.yaml`, `skills-lock.json` und die Beispiel-Umgebungsdatei in
der Schreibhoheit der Rolle `warden`.

**Retrospektive.** Was gut lief: die Rollen-/Gate-Trennung und TDD über
Worktrees hielten den Ablauf nachvollziehbar und ließen Befunde gezielt an
die zuständige Lane zurückspielen. Zu verbessern: den Scope eines Tasks von
Anfang an vollständig schneiden – in TASK-16 musste die echte Verdrahtung
nachgeliefert werden – und Lockdateien von Anfang an mitcommitten.

## Architektur

| Komponente | Aufgabe | Technologie |
|---|---|---|
| `crates/calc-core` | Dezimaldomäne, Validierung, OTel-Helfer | Rust, `num-bigint` |
| `services/backend` | gRPC-Service, Worker, Datenbankzugriff und Stream-Publisher | Rust, `tokio-postgres`, `deadpool-postgres` |
| `services/frontend` | REST, gRPC-Client, Verlauf, Redis-Reader und OTel-Gateway | Rust, `axum`, `tokio`, `reqwest` |
| `services/webui` | Statische Oberfläche und Nginx-Proxy | HTML, CSS, JavaScript, Nginx |
| `db` | Persistenz | PostgreSQL |
| `mq` | Ergebnisstream | Redis Streams |
| `otel-collector`, `oteltui` | Sammlung und Darstellung von Telemetrie | OpenTelemetry |

Details: [Architektur](architecture.md), [Spezifikation](SPECS.md) und
[Observability](observability.md).

## Technischer Rahmen

Rust-Toolchain ausschließlich im Container über `scripts/cargo.sh`; auf dem Host
ist Rust nicht vorhanden. Compose-Stack: PostgreSQL 16.6, Redis 7.4.1,
unprivilegiertes Nginx mit OTel-Modul, Collector Contrib und `otel-tui`.
Container-Details stehen in [SPECS.md](SPECS.md#6-container-topologie-und-härtung).

## Qualität

Verbindliche Pflichtbefehle und Hook-Prüfungen stehen in
[quality.md](quality.md). Die Testpyramide ist Unit, Integration,
End-to-End sowie Bats-Tests für Shell-Werkzeuge und Hooks.

## Projektstatus

Das Projektfundament und der vollständige Anwendungsstack sind im Repository
vorhanden: Rust-Workspace mit `crates/calc-core`, `services/backend` und
`services/frontend`, statische WebUI unter `services/webui`, Datenbankdienst
unter `services/db`, Collector-Konfiguration unter `services/otel` und der
Compose-Stack in `podman-compose.yml`. Verantwortliche Personen und
Zieltermine sind nicht festgelegt.

## Versionierung

SemVer ist verbindlich. Versionsquelle ist die erste vorhandene Datei aus
`Cargo.toml` (`[package].version`), `pyproject.toml`, `package.json` und
`VERSION`. Tags verwenden `vX.Y.Z`; Änderungen werden in
[CHANGELOG.md](../CHANGELOG.md) geführt.
