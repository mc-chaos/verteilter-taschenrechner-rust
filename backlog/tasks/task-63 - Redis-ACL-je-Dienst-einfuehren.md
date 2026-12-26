---
id: TASK-63
title: 'Redis: ACL je Dienst einfuehren'
status: Done
assignee: []
created_date: '2026-12-17 21:12'
updated_date: '2026-12-18 16:48'
labels: []
dependencies: []
references:
  - docs/security.md
type: enhancement
ordinal: 184000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Frontend und Backend nutzen getrennte Redis-Nutzer mit minimalen Rechten
- [x] #2 Passwoerter kommen ausschliesslich aus der Umgebung
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: warden
created: 2026-12-18 16:48
---
Redis-ACL je Dienst umgesetzt: getrennte Nutzer frontend (XREAD auf calc:result:*) und backend (XADD/EXPIRE), Passwoerter aus config/env-template (Migration in stack-up.sh, Platzhalter in stack-down.sh). ACL-Probe gegen redis:7.4.1-alpine: frontend XREAD ok / XADD NOPERM; backend XADD ok / XREAD NOPERM; fremder Key NOPERM; falsches Passwort WRONGPASS. yamllint, shellcheck, podman-compose config, bats tests/unit (140 ok) und doctor.sh gruen.
---
<!-- COMMENTS:END -->
