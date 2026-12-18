---
id: TASK-54.2.2
title: Offene Risiken als Tasks anlegen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:12'
labels: []
dependencies: []
references:
  - docs/threat-model.md
parent_task_id: TASK-54.2
type: task
ordinal: 163000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Jedes offene Risiko hat einen Entscheidungs- oder Umsetzungs-Task
- [ ] #2 Jeder Task nennt Schweregrad und Rolle
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:12
---
Read-only-Abgleich threat-model.md gegen security-architecture.md: Die Kernaussagen stimmen ueberein, aber mehrere Risiken fehlen oder sind in security-architecture.md unterbewertet: Collector-OIDC-Absicherung (F-02), metrics_net-Restgrenze (F-03), fehlendes /auth/v1-Rate-Limit (F-04), Admin-Retention und Admin-Sub-Wechsel (F-05), Signatur-Check-Entscheidung und issuer-proxy (F-06); die OTLP-Schutzschicht ist zwischen den Dokumenten widerspruechlich formuliert (F-01). fine-concept-auth.md ist teils historischer Zielzustand (F-07).
Folge-Tasks angelegt: TASK-59, TASK-60, TASK-61, TASK-62, TASK-63, TASK-64, TASK-65.
---
<!-- COMMENTS:END -->
