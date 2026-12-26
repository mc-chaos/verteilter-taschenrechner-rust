---
id: TASK-65
title: 'docs: security-architecture.md um Restrisiken des Threat-Models ergaenzen'
status: Done
assignee: []
created_date: '2026-12-17 21:12'
updated_date: '2026-12-18 07:45'
labels: []
dependencies: []
references:
  - docs/security-architecture.md
type: docs
ordinal: 186000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Collector-OIDC und metrics_net-Restgrenze und /auth/v1-Rate-Limit und Admin-Risiken sind ergaenzt
- [x] #2 Keine Aussage ohne Beleg im Threat-Model
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: documenter
created: 2026-12-18 07:45
---
docs/security-architecture.md um 'Restrisiken und Grenzen' ergaenzt (OTLP-Kette, metrics_net, /auth/v1-Rate-Limit, Admin-Retention/-Sub, akzeptierte Image-/step-ca-Risiken, issuer-proxy), jeweils mit Beleg im Threat-Model. Bewusst nicht aufgenommen, weil im Threat-Model unbelegt: Bearer-Challenge und Namespace-Teilen des issuers - dafuer muesste zuerst threat-model.md ergaenzt werden. Scoped markdownlint und Link-Check gruen; Merge nach main.
---
<!-- COMMENTS:END -->
