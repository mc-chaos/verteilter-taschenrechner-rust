---
id: TASK-75
title: >-
  Compose: db read_only und tmpfs sowie Collector tmpfs nachziehen oder
  begruenden
status: Done
assignee: []
created_date: '2026-12-17 21:17'
updated_date: '2026-12-18 17:30'
labels: []
dependencies: []
references:
  - podman-compose.yml
type: task
ordinal: 196000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Jede Abweichung ist entweder behoben oder in security.md begruendet
- [x] #2 Der Stack startet danach weiter
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: warden
created: 2026-12-18 17:30
---
db gehaertet: read_only true plus tmpfs fuer /tmp und /var/run/postgresql; calc_pgdata bleibt beschreibbar. Collector hatte /tmp-tmpfs bereits. Nachweis: yamllint 0, podman-compose config -q 0, ephemerer db-Container mit read_only und pg_isready 0 (accepting connections). docs/security.md-Nachzug bleibt Governance.
---
<!-- COMMENTS:END -->
