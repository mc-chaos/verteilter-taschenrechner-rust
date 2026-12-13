---
id: TASK-28
title: Council-Befunde der Dokumentation beheben
status: Done
assignee: []
created_date: '2026-12-13 18:24'
updated_date: '2026-12-13 22:11'
labels: []
dependencies: []
ordinal: 60000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Befunde aus der Doku-Bewertung in TASK-11.6.1 abarbeiten (Vollstaendigkeit, Konsistenz, Ist-Zustand, Security/Threat-Model, Nachvollziehbarkeit).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Jeder Befund ist behoben oder als begruendete Entscheidung dokumentiert
- [x] #2 Markdownlint, Link-Check und Bats sind gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-13 18:44
---
Council-Befunde behoben: AGENTS.md Sprachregel/Nachweis-Aussage angeglichen (bddc355); Secrets-Quelle-Kommentare in services/otel/otel-collector-config.yaml und scripts/stack-up.sh korrigiert (72e1c48); Metrics-Netz-Exposure in services/webui/nginx.conf dokumentiert (7298c2c); Test in tests/unit/compose_stack.bats für Doku unter config/ angepasst (0e12fea); SECURITY.md und docs/* (inkl. docs/plan.md) überarbeitet (5bc80e5). Validierung grün: markdownlint, check-relative-links, yamllint, shellcheck, bats (95 ok).
---

author: orchestrator
created: 2026-12-13 22:11
---
Vom Menschen im Chat abgenommen (T28: Abnahme).
---
<!-- COMMENTS:END -->
