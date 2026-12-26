---
id: TASK-52.3.2
title: Sicherheitsdoku nachziehen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-18 07:22'
labels: []
dependencies: []
references:
  - docs/security.md
parent_task_id: TASK-52.3
type: docs
ordinal: 155000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 security.md und security-architecture.md entsprechen dem bestaetigten Stand
- [x] #2 Jede Korrektur nennt den ausloesenden Befund
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: documenter
created: 2026-12-18 07:22
---
docs/security.md nachgezogen mit Befund-Verweisen: interne Strecken ueberwiegend Klartext-HTTP (Restrisiko, TASK-54.1.1 F-02); OTLP-Kette (Nginx reicht Authorization durch, Frontend-Session 401 mit Bearer-Challenge, Collector-OIDC Audience otlp-collector, ungueltige Telemetrie wird verworfen; TASK-57.2.1 B-003, TASK-55.2.1, TASK-54.1.1 F-10); config/local-secrets.conf in .gitignore:30 (TASK-52.2.2); Collector ohne tmpfs (TASK-52.1.2 BF-04) und db-Ausnahmen read_only/tmpfs/cap_drop (BF-01/BF-02); neuer Abschnitt 'Repository- und CI-Schutz (GitHub)' mit verifizierten Repo-Einstellungen. Scoped markdownlint und Link-Check gruen; Merge nach main.
---
<!-- COMMENTS:END -->
