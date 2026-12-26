---
id: TASK-54.2.1
title: Risikobewertung mit security-architecture.md abgleichen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-18 07:45'
labels: []
dependencies: []
references:
  - docs/security-architecture.md
parent_task_id: TASK-54.2
type: task
ordinal: 162000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Risiken und Massnahmen stimmen in beiden Dokumenten ueberein
- [ ] #2 Widersprueche sind namentlich aufgelistet
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-18 07:31
---
Read-only-Abgleich threat-model.md gegen security-architecture.md (zusaetzlich security.md, fine-concept-auth.md, adr-0002).
Kernaussagen gleich: Vertrauensgrenze und Exposition, Netzsegmentierung, TLS-Terminierung per step-ca, Token-Pruefung je Komponente, owner=sub, 404 ohne Existenzleck, DB-Haertungs-Ausnahmen, interne Klartext-Strecken.
Abweichungen:
F-01 hoch - die OTLP-Schutzschicht ist zwischen den Dokumenten widerspruechlich formuliert (Session-Gate vs. Collector-OIDC).
F-02 hoch - Collector-OIDC-Absicherung fehlt in security-architecture.md.
F-03 mittel - metrics_net-Restgrenze ist dort unterbewertet.
F-04 mittel - fehlendes /auth/v1-Rate-Limit und otp_resend-Risiko fehlen dort.
F-05 mittel - Admin-Retention und Admin-Sub-Wechsel fehlen dort.
F-06 niedrig - Signatur-Check-Entscheidung, issuer-proxy und oteltui-Details fehlen dort.
F-07 niedrig - fine-concept-auth.md ist teils historischer Zielzustand.
AC2 (Widersprueche namentlich) erfuellt; AC1 (Risiken und Massnahmen stimmen ueberein) NICHT erfuellt - Behebung ueber TASK-65 und die Folge-Tasks aus TASK-54.2.2.
---

author: orchestrator
created: 2026-12-18 07:45
---
Nach TASK-65 stimmen die Risiken und Massnahmen in threat-model.md und security-architecture.md ueberein. Offene Nuance: die Bearer-Challenge am OTLP-Gateway steht nur in security.md/architecture.md/SPECS.md, nicht im Threat-Model - bei naechster Doku-Pflege dort ergaenzen. AC2 war bereits erfuellt.
---
<!-- COMMENTS:END -->
