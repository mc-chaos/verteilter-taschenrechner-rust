# Plan

[README.md](../README.md) → [docs/index.md](index.md) → **plan.md**

Dieser Plan beschreibt den Ist-Zustand der Meilenstein-Folge
`M0` bis `M10` aus [PROJECT.md](PROJECT.md#milestones) und den
Backlog-Task-Status in `backlog/`. Er gehört zum AC4-Paket
(Aufgabe #4 in `TASK-11`: Dokumentation vollständig, darunter
das Ziel und der Plan); das Epic `TASK-11.4` ist abgeschlossen.
Der Plan nennt keine Zieltermine und keine verantwortlichen
Personen: Beides ist in [PROJECT.md](PROJECT.md#milestones)
als „nicht festgelegt“ geführt.

## Reihenfolge und Abhängigkeiten

Die Meilensteine bilden eine lineare Folge: `M0` → `M1` →
`M2` → … → `M10`. Jeder Meilenstein setzt den Abschluss des
vorherigen voraus; ein Meilenstein gilt als abgeschlossen,
wenn sein Milestone-Task in `backlog/` auf `Done` steht
([PROJECT.md](PROJECT.md#milestones)). Parallele Arbeit ist
innerhalb eines Meilensteins über getrennte Tasks, Branches
und Worktrees mit disjunkten Schreibbereichen möglich
(siehe [workflow.md](workflow.md#7-schreibhoheit-der-rollen));
die Reihenfolge der Meilensteine selbst bleibt linear.

## Meilensteine

| Kennung | Meilenstein | Ziel / Ergebnis | Status | Backlog-Task-ID |
|---|---|---|---|---|
| `M0` | create Skeleton | Rust-Workspace-Skeleton (`TASK-12`) | abgeschlossen | `TASK-1` |
| `M1` | Walking Skeleton | dünner, lokal startbarer End-to-End-Schnitt durch die vorgesehenen Komponenten | abgeschlossen | `TASK-2` |
| `M2` | Konzept und Anforderungs-Dokumentation | Konzept- und Anforderungsstand | abgeschlossen | `TASK-3` |
| `M3` | Repository Infrastruktur | Repository- und Governance-Grundlagen | abgeschlossen | `TASK-4` |
| `M4` | crates/calc-core | Dezimaldomäne und Protokoll im gemeinsamen Kern | abgeschlossen | `TASK-5` |
| `M5` | Services | Backend, Frontend und WebUI als Dienste | abgeschlossen | `TASK-6` |
| `M6` | DB + MQ + otel-collector | PostgreSQL, Redis-Stream und Collector im Compose-Stack | abgeschlossen | `TASK-7` |
| `M7` | abnahme-Tests inkl. E2E-Observability Testing | Abnahme-, E2E- und Observability-Tests | abgeschlossen | `TASK-8` |
| `M8` | Dokumenation vollständig, geprüft und abgenommen | vollständige, geprüfte Dokumentation | abgeschlossen | `TASK-9` |
| `M9` | Github CI funktioniert fehlerfrei | Workflow-Vorbereitung, später auf GitHub aktiviert (siehe unten) | abgeschlossen | `TASK-10` |
| `M10` | Abnahme durch einen Menschen | menschliche Abnahme nach [abnahme.md](abnahme.md) | abgeschlossen | `TASK-11` |

Der Status `abgeschlossen` folgt dem `TASK`-Status `Done` in
`backlog/`; `M10`/`TASK-11` steht auf `Done`: `TASK-11.6.1`
(AC6) ist durch menschliche Freigabe erledigt, der
menschliche Testlauf `TASK-11.7` (AC7, TraceID-Prüfung in
der Otel-TUI) ist `Done`, und alle Findings sind
geschlossen (`OFFEN` 0).

Zu `M9`: Der GitHub-Actions-Workflow in
`.github/workflows/ci.yml` war zum Abschluss von `M9` eine
**inaktive Vorbereitung** und nie gelaufen. Inzwischen liegt
das Projekt auf GitHub (Remote `upstream`; Pull Request #1
und #2 sind gemergt) und der Workflow läuft bei Push und
Pull Request. `M9` bleibt als Vorbereitung abgeschlossen;
maßgeblich bleiben die lokalen Gates. Details stehen in
[quality.md](quality.md#github-ci).

## Rollenverantwortung

Die Rollen schreiben ausschließlich in ihrer Schreibhoheit
([workflow.md](workflow.md#7-schreibhoheit-der-rollen),
[AGENTS.md](../AGENTS.md), Abschnitt 0). Die Zuordnung unten
nennt die federführende Rolle je Ergebnisart; Beiträge der
übrigen Rollen laufen über eigene Tasks.

| Rolle | Verantwortung im Plan | Schreibrecht (Kurzform) |
|---|---|---|
| `orchestrator` | Verteilung, Routing und Merge-Freigabe nach grünen Gates; pflegt außerdem den Backlog über die freigegebenen Werkzeuge | `AGENTS.md`, Codemap-Dateien, `backlog/**` (über CLI/Skript) |
| `governance` | Dokumentation, Entscheidungen und Abnahmevorbereitung (`docs/`, `README.md`, `CHANGELOG.md`, `SECURITY.md`) | `docs/`, `README.md`, `CHANGELOG.md`, `SECURITY.md`, `.agents/`, `CLAUDE.md` |
| `smith` | Anwendungscode und Manifeste (Workspace, Dienste, Toolchain-Integration) | `crates/`, `proto/`, `services/backend/frontend/webui/`, Manifeste |
| `prover` | Tests ohne Manifeste (Unit, Integration, E2E, Bats) | `tests/` ohne Manifeste |
| `warden` | Infrastruktur und Werkzeuge (Compose, `config/`, `scripts/`, Hooks, Workflows) | u. a. `podman-compose.yml`, `config/`, `scripts/`, `.githooks/`, `.github/workflows/` |
| `backlog` | Task-Anlage, Status und Gate-Kommentare über die `backlog`-CLI | `backlog/` |

## Nächster Schritt

Kein weiterer Meilenstein ist offen: `M0` bis `M10` sind
abgeschlossen, `TASK-11` steht auf `Done`. Die lokalen
Gates bleiben maßgeblich; CI läuft nicht
(siehe [quality.md](quality.md#github-ci)).
