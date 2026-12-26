---
id: TASK-58.2.1
title: Vorschlaege dokumentieren
status: Done
assignee: []
created_date: '2026-12-17 20:38'
updated_date: '2026-12-18 07:11'
labels: []
dependencies: []
references:
  - docs/principles.md
parent_task_id: TASK-58.2
type: enhancement
ordinal: 178000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Jeder Vorschlag nennt Aufwand und Risiko und erwartete Wirkung und Messkriterium
- [x] #2 Kein Vorschlag entfernt einen Service oder ein Netz
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: documenter
created: 2026-12-18 07:11
---
docs/simplification.md angelegt und in docs/index.md eingetragen. Sieben Vorschlaege mit Beleg, erwarteter Wirkung, Aufwand, Risiko, Messkriterium und Status: R-01 Telemetrie-Baustein, R-02 Redis-Protokollkonstanten, R-03 Null-Divisions-Meldung, R-04 SQL-Zeitformat, H-BE-1 Redis-Verbindung (Messung zuerst), H-CORE-1 BigInt-Allokationen (Messung zuerst), H-FE-1 calculate-Pfad (Messung zuerst). Zurueckgestellt: R-05, R-06, WebUI-JS-Validierung, H-CORE-2, H-FE-2, H-FE-3. Kein Vorschlag entfernt einen Service, ein Netz oder eine Schnittstelle. Zeilenangaben gegen den Branch-Stand geprueft und wo noetig korrigiert (error.rs, soap_client.rs). Scoped markdownlint und Link-Check gruen; Merge nach main.
---
<!-- COMMENTS:END -->
