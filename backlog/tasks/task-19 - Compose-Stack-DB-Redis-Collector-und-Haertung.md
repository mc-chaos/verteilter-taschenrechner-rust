---
id: TASK-19
title: 'Compose-Stack: DB, Redis, Collector und Haertung'
status: In Progress
assignee: []
created_date: '2026-12-12 14:32'
updated_date: '2026-12-12 18:32'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 19000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 podman-compose.yml definiert edge_net (nur webui und frontend) und core_net
- [ ] #2 Nur webui bindet einen Host-Port an Loopback 8080
- [ ] #3 PostgreSQL 16.6 mit pg_otel und Init-Schema; Named Volume calc_pgdata
- [ ] #4 Redis 7.4.1 mit Passwortschutz
- [ ] #5 Collector Contrib konfiguriert OTLP-Empfang, PostgreSQL- und Redis-Receiver, memory_limiter, filter/drop_healthz und batch
- [ ] #6 Alle Container sind gehaertet (gepinnte Tags, non-root, read-only wo spezifiziert, cap_drop ALL, no-new-privileges)
- [ ] #7 Secrets kommen nur zur Laufzeit aus config/local-secrets.conf
- [ ] #8 Healthchecks und Abhaengigkeiten entsprechen der Spezifikation
<!-- AC:END -->
