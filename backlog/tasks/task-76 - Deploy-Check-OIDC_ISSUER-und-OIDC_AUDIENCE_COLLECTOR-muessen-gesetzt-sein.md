---
id: TASK-76
title: 'Deploy-Check: OIDC_ISSUER und OIDC_AUDIENCE_COLLECTOR muessen gesetzt sein'
status: Done
assignee: []
created_date: '2026-12-17 21:17'
updated_date: '2026-12-18 17:43'
labels: []
dependencies: []
references:
  - podman-compose.yml
type: enhancement
ordinal: 197000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Fehlende Variablen verhindern den Start mit klarer Meldung
- [x] #2 Der Check ist getestet
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: warden
created: 2026-12-18 17:43
---
Fachlich erfuellt: OIDC_ISSUER und OIDC_AUDIENCE_COLLECTOR sind in podman-compose.yml per :?-Pflicht durchgereicht, in scripts/stack-up.sh unter required_keys mit deutscher Abbruchmeldung geprueft und in config/env-template vorhanden. AC2 jetzt belegt: tests/unit/compose_stack.bats prueft die exakten :?-Werte aller Verbraucher, tests/unit/stack_up.bats prueft den Abbruch bei fehlendem OIDC_AUDIENCE_COLLECTOR (Exit 1, exakte FEHLER-Meldung). Beide Laeufe gruen.
---
<!-- COMMENTS:END -->
