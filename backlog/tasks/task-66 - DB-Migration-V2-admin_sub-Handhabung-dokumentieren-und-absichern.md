---
id: TASK-66
title: 'DB-Migration V2: admin_sub-Handhabung dokumentieren und absichern'
status: Done
assignee: []
created_date: '2026-12-17 21:13'
updated_date: '2026-12-18 16:54'
labels: []
dependencies: []
references:
  - services/db/migrations
type: task
ordinal: 187000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compose und Doku nennen PGOPTIONS mit app.admin_sub fuer Bestandsdaten
- [x] #2 V2 bricht ohne admin_sub nicht unerwartet ab (oder Fehlermeldung ist eindeutig)
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-18 16:54
---
V2-Handhabung geprueft: bereits umgesetzt und gruen, kein Smith-Codechange noetig. Compose: podman-compose.yml (Dienst migrate) setzt PGOPTIONS: ${PGOPTIONS:-}; scripts/stack-up.sh ermittelt den Admin-Sub (ADMIN_SUB oder Rauthy-Admin-API) und exportiert PGOPTIONS=-c app.admin_sub=...; services/db/migrations/README.md dokumentiert PGOPTIONS und SET app.admin_sub. V2 liest NULLIF(current_setting('app.admin_sub', true), ''), backfillt herrenlose Eintraege und setzt NOT NULL erst danach in derselben Transaktion; ohne Wert bricht sie mit eindeutiger deutscher Meldung ab (kein stiller Fallback). Nachweis: bats --filter 'V2 ordnet Alt-Daten' tests/unit/db_migrations.bats -> 1/1 ok; scripts/cargo.sh test -p calc-backend migrate -> 6 passed. Rest-Luecke ausserhalb Smith-Scope: docs/fine-concept-auth.md Abschnitt 2.6 nennt PGOPTIONS nicht (governance).
---
<!-- COMMENTS:END -->
