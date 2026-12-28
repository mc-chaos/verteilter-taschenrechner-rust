# Dokumentations-Index

[README.md](../README.md) → **docs/index.md** → [PROJECT.md](PROJECT.md)

Dieser Index führt auf vorhandene Projekt- und Governance-Dokumente.
Pflichtlektüre vor jeder Aufgabe ist die
[codemap.md](../codemap.md) (Repository Atlas); der schlanke
Claude-Einstieg steht in [CLAUDE.md](../CLAUDE.md) und verweist
auf [AGENTS.md](../AGENTS.md) als Single Source of Truth.

## Projekt

- [PROJECT.md](PROJECT.md) — Zweck, Ziele und Projektstatus.
- [SPECS.md](SPECS.md) — verbindliche fachliche und technische Spezifikation.
- [architecture.md](architecture.md) — Komponenten, Schnittstellen und
  Datenfluss.
- [observability.md](observability.md) — OTel-Signale, Collector und
  Korrelation.
- [security.md](security.md) — Secrets, interne Dienstkommunikation und
  Container-Härtung.
- [SECURITY.md](../SECURITY.md) — unterstützte Versionen und
  Meldung von Sicherheitslücken.
- [testing.md](testing.md) — Teststrategie und Nachweise.
- [principles.md](principles.md) — Entwicklungs- und Fachprinzipien.
- [abnahme.md](abnahme.md) — M10-Abnahme: Checkliste und
  Entscheidungsvorlage für einen Menschen.
- [findings.md](findings.md) — Findings-Inventar zu AC5
  (`TASK-11.5.1`): behoben, Entscheidung oder offen.
- [PDR-0002](pdr-0002-auth-rollen-und-per-user-historie.md)
  — Authentifizierung, Rollen und per-User-Historie
  (`TASK-33.3`).
- [ADR-0002](adr-0002-auth-idp-tls.md)
  — AuthN/AuthZ, IdP, TLS und per-User-Historie
  (`TASK-33.4`).
- [ADR-0003](adr-0003-grpc-backend.md)
  — gRPC-Vertrag zwischen Frontend und Backend, Supersede von ADR-0001
  (`TASK-86`).
- [design-auth.md](design-auth.md) — Feinkonzept zu
  Authentifizierung, Rollen, per-User-Historie und
  Telemetrie (`TASK-33.6`).
- [fine-concept-auth.md](fine-concept-auth.md) —
  Feinkonzept fuer Compose, IdP, TLS und `nginx` zu
  `M11` (`TASK-33.7`).
- [simplification.md](simplification.md) — Vereinfachungs- und
  Beschleunigungsvorschläge bei gleicher Service-, Netz- und
  Schnittstellenstruktur (`M12`).

## Dokumentationspaket M10 (AC4)

- [plan.md](plan.md) — Plan zur Meilenstein-Folge `M0` bis
  `M10`: Ziele, Ergebnisse, Status und Rollen (AC4 aus
  `TASK-11`).
- [concept.md](concept.md) — Konzeptdokument zu TASK-11.4.7:
  Zielbild, Umsetzung und Grenzen.
- [adr-0001-rest-soap-rust-stack.md](adr-0001-rest-soap-rust-stack.md)
  und [pdr-0001-anonymer-dezimalrechner.md](pdr-0001-anonymer-dezimalrechner.md)
  — ADR und PDR zu TASK-11.4.1; ADR-0001 ist durch ADR-0003 abgelöst.
- [architecture-diagrams.md](architecture-diagrams.md) —
  Architekturzeichnungen zu TASK-11.4.4: Infrastruktur und
  Services getrennt als Mermaid.
- [data-flow.md](data-flow.md) — Datenflussdiagramm zu
  TASK-11.4.3.
- [security-architecture.md](security-architecture.md) —
  Security-Architektur zu TASK-11.4.5.
- [threat-model.md](threat-model.md) — Threat-Model zu
  TASK-11.4.2 für alle Architektur-Bestandteile.
- [process-components.md](process-components.md) — Prozess-
  und Komponentenbeschreibung zu TASK-11.4.6.

## Zusammenarbeit und Qualität

- [agents.md](agents.md) — Rollen und belegte Agentenzuständigkeiten; die
  verbindliche Schreibhoheit bleibt in `AGENTS.md` und `workflow.md`.
- [communication.md](communication.md) — Agent-Bus, Backlog-Kommunikation und
  Ablage der Gate-Voten.
- [post-finish.md](post-finish.md) — bestehende Abschlusskriterien und
  Folgeschritte für Meilensteine.
- [best-practices-code-dokumentation.md](best-practices-code-dokumentation.md)
  — Empfehlungen für Rust-Dokumentationskommentare.
- [skills-review.md](skills-review.md) — vollständiges Register der
  Agent-Skills und Prüfpunkte; Abgleich mit `skills-lock.json` durch
  `scripts/skills-review-check.sh`.
- [workflow.md](workflow.md) — Branches, Worktrees, Commits, Merge und
  Schreibhoheit.
- [task-management.md](task-management.md) — Backlog, Hierarchie und
  Task-Regeln.
- [project-start.md](project-start.md) — Gate-Kette, Prüfvoten und Abschluss.
- [quality.md](quality.md) — Pflichtprüfungen, Hooks und Formatregeln.
- [lsp.md](lsp.md) — OpenCode Language Server-Konfiguration.
- [tools.md](tools.md) — Werkzeugquellen und Beschaffung.
- [suggested_skills.md](suggested_skills.md) — Skills und Empfehlungen.
- [robotframework-atdd.md](robotframework-atdd.md) — vorhandene
  Robot-Framework-Akzeptanzsuite für Auth und ihre ATDD-Einordnung.
- [../AGENTS.md](../AGENTS.md) — verbindliche Agentenregeln.
- [../.agents/skills/judge/SKILL.md](../.agents/skills/judge/SKILL.md) —
  Prüfung von Abnahmekriterien und Nachweisen.

## Vorlagen

- [templates/feature.md](templates/feature.md)
- [templates/bug.md](templates/bug.md)
- [templates/refactor.md](templates/refactor.md)
- [templates/review.md](templates/review.md)
- [templates/adr.md](templates/adr.md)
- [templates/pdr.md](templates/pdr.md)
- [templates/spec-delta.md](templates/spec-delta.md)
- [templates/spec.md](templates/spec.md)
- [templates/analyse.md](templates/analyse.md)
- [templates/backlog-config.yml](templates/backlog-config.yml)
- [templates/decision.md](templates/decision.md)
- [templates/epic.md](templates/epic.md)
- [templates/frage.md](templates/frage.md)
- [templates/meilensteine.md](templates/meilensteine.md)
- [templates/meilenstein.md](templates/meilenstein.md)
- [templates/planung.md](templates/planung.md)
- [templates/release.md](templates/release.md)
- [templates/spike.md](templates/spike.md)
- [templates/story.md](templates/story.md)
- [templates/task.md](templates/task.md)
- [templates/votum.md](templates/votum.md)

Die Anker-Kette beginnt in [README.md](../README.md), führt über diesen Index
und weiter zu [PROJECT.md](PROJECT.md) sowie den Themen-Dokumenten.
