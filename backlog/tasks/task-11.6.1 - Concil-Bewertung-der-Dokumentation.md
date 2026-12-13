---
id: TASK-11.6.1
title: Concil-Bewertung der Dokumentation
status: Done
assignee: []
created_date: '2026-12-13 11:54'
updated_date: '2026-12-13 22:17'
labels: []
dependencies: []
references:
  - docs/SPECS.md
parent_task_id: TASK-11.6
type: task
ordinal: 53000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Blockiert: Definition von Concil offen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Concil bewertet die Dokumentation
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-13 14:45
---
"Concil" bezeichnet das Council aus oh-my-opencode-slim (Bewertung wird per Keyword aufgerufen); die Durchführung ist ein menschlicher Schritt (Assignee Mensch).
---

author: judge
created: 2026-12-13 18:23
---
Verdikt Vollstaendigkeit: gelb (9/10 Punkte vorhanden und abgedeckt).
F1 hoch: Plan nur als Meilensteinliste ohne Termine, Abhaengigkeiten und Verantwortliche (docs/PROJECT.md:57-67, :128); kein eigenstaendiges Plan-Dokument.
F2 niedrig: Threat-Model ohne Risiko-Bewertung und ohne vollstaendige Bedrohungskategorien (docs/threat-model.md:87-100).
F3 niedrig: Telemetrie-Fluss im Datenflussdiagramm nur als Prosa, nicht als Diagramm (docs/data-flow.md:61-72).
---

author: oracle
created: 2026-12-13 18:23
---
Verdikt Konsistenz: gelb. Ist-Zustand: gelb.
hoch: docs/process-components.md:62-64 sagt, das Frontend-OTLP-Relay werde nach Verbindungsfehler nicht neu gestartet; tatsaechlich Neustart-Schleife (services/frontend/src/otel.rs:168, main.rs:50; docs/observability.md:185-192).
mittel: docs/abnahme.md:227-228 behauptet Tag nach Abnahme-Welle gesetzt, obwohl Abnahme aussteht (vgl. :25-28, :215-219; CHANGELOG.md:8 ohne [0.1.0]); docs/PROJECT.md:66 M9 abgeschlossen trotz inaktiver CI; Sprachregel AGENTS.md:356-358 (Englisch) vs. :288-289 und docs/principles.md:38 (Deutsch); docs/observability.md:153-155 unkomprimiertes JSON, Konfiguration setzt aber nur compression none (services/otel/otel-collector-config.yaml:103-107).
niedrig: docs/workflow.md:113/:125 veraltet zu SECURITY.md; docs/security-architecture.md:61 behauptet non-root/read_only/cap_drop ALL, db-Ausnahmen fehlen; Kommentare in services/otel/otel-collector-config.yaml:10-11 und scripts/stack-up.sh:201 nennen env_file, das es nicht gibt; docs/findings.md:93 (F-32) Zeilenverweise driften.
---

author: paladin
created: 2026-12-13 18:23
---
Verdikt Security/Threat-Model: gelb (keine Blocker, alle Befunde niedrig).
F1: metrics_net als exklusiver Scrape-Pfad beschrieben, tatsaechlich gemeinsames L2-Segment (docs/threat-model.md:16-20, docs/security.md:16-17).
F2: tls.insecure des PostgreSQL-Receivers fehlt im Threat-Model (docs/threat-model.md:55-59, services/otel/otel-collector-config.yaml:29-30).
F3: Debug-Exporter-Host-Egress nur als aus erwaehnt (otlphttp/otel_mcp an host.containers.internal:4318).
F4: heute kein nutzbarer Meldekanal (SECURITY.md:28-32, kein Remote).
F5: keine explizite Asset-Liste im Threat-Model.
F6: Scrape-Richtung in den Diagrammen umgekehrt (Collector pullt; docs/security-architecture.md:35, docs/architecture-diagrams.md:47).
F7: db-Restrisiko unvollstaendig (kein read_only, Root-Einstiegspunkt).
---

author: chronicler
created: 2026-12-13 18:23
---
Verdikt Nachvollziehbarkeit: gelb.
mittel: falscher Commit-Beleg fuer F-42 (docs/findings.md:66, :102 nennen a864f8a; passend ist 0f723d8); AC7-Pruefschritt (TraceID/OTel-TUI) fehlt in docs/abnahme.md (docs/findings.md:140 verweist darauf).
niedrig: CLAUDE.md und codemap.md vom Index nicht verlinkt (docs/index.md:5); Zeilendrift bei Fundstellen in docs/findings.md (:101, :103, :122, :112); tmp/ci-proposed.yml nicht rekonstruierbar (:61-63, :138-139); docs/nachweise/ als Ist beschrieben, existiert nicht (docs/quality.md:153 u.a.); veralteter pyproject.toml-Satz (docs/robotframework-atdd.md:38-39); suggested_skills.md ohne Ruecklink-Kette; SPECS-Quellen ohne Pin (docs/SPECS.md:761-770); OpenCode-V2-Aussagen ohne Quelle (docs/lsp.md:15-36); backlog.md taskID falscher Dateiname (docs/PROJECT.md:55).
---

author: orchestrator
created: 2026-12-13 18:23
---
Der Council ist in dieser Sitzung nicht verfuegbar; die Bewertung erfolgte durch ein Ersatz-Panel (judge, oracle, paladin, chronicler) mit denselben vier Kriterien. Die Freigabe durch den Menschen steht aus (TASK-11.6.1 ist dem Menschen zugewiesen).
---

author: orchestrator
created: 2026-12-13 22:17
---
Menschliche Freigabe im Chat (T11.6.11: Freigabe) fuer die Doku-Bewertung des Ersatz-Panels.
---
<!-- COMMENTS:END -->
