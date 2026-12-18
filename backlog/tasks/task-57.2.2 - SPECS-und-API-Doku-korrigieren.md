---
id: TASK-57.2.2
title: SPECS und API-Doku korrigieren
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-18 07:17'
labels: []
dependencies: []
references:
  - docs/SPECS.md
parent_task_id: TASK-57.2
type: docs
ordinal: 175000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 SPECS.md beschreibt den bestaetigten Ist-Zustand
- [x] #2 Jede Korrektur nennt den ausloesenden Befund
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: documenter
created: 2026-12-18 07:17
---
docs/SPECS.md an fuenf Stellen minimal korrigiert, jede mit Befund-Hinweis: B-001 - 503-Ausnahme fuer GET /api/results/{id} bei ungebundenem Reader bzw. DB-Fehler (404 bleibt fuer Zugriffs-/Existenzfehlschlace); B-002 - Verlauf-DB-Fehlerformat als 503 mit detail-Vertrag in Abschnitt 3 und Verweis in Abschnitt 13; B-003 - OTLP-Zustaendigkeiten (Frontend-Session 401, Authorization-Weiterleitung, Collector-OIDC mit Audience otlp-collector, Nginx prueft nicht selbst) in Abschnitt 3 und FR-04. Keine stillen Vertragsaenderungen - jede Stelle ist markiert. Scoped markdownlint (nur Baseline-Ausnahmen) und Link-Check gruen; Merge nach main.
---
<!-- COMMENTS:END -->
