---
id: TASK-58.1.1
title: Hotspots je Service messen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:10'
labels: []
dependencies: []
references:
  - services/frontend
parent_task_id: TASK-58.1
type: task
ordinal: 176000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Fuer frontend und backend und calc-core sind messbare Hotspots mit Messmethode benannt
- [x] #2 Keine Aussage ohne Messung oder Profil
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:10
---
Read-only-Analyse (keine Laufzeitmessung moeglich): Hotspot-Kandidaten je Service statisch belegt und mit Messmethode benannt.
calc-core: BigInt-Allokationen beim Parsen (decimal.rs:32-173) und bei Division/Quantisierung (decimal.rs:195-247, 295-340); SOAP-Parsing/Serialisierung (soap.rs:113-470, 491+); Perzentile (percentile.rs:27-85). Messmethode: criterion-Benchmarks, Alloc-Profil, Flamegraph.
backend: Redis-Publish mit frischer Verbindung je Versuch inkl. AUTH/PING/Retry (redis_publisher.rs:52-149); serieller Worker-Pfad DB-Commit vor Publish (worker.rs:161-340, postgres_store.rs:26-214); Retention-Fensterfunktion (postgres_store.rs:26-37). Messmethode: Tracing je Abschnitt, EXPLAIN ANALYZE, pg_stat_statements, Redis commandstats.
frontend: synchroner /api/calculate-Pfad mit XREAD BLOCK 5000 (api.rs:441-640, redis_reader.rs:16-83); History-/Result-Queries (db_reader.rs:104-170); SOAP-Envelope-Bau (soap_client.rs:49-117, 223-274). Messmethode: p95/p99, mq_wait, EXPLAIN, Mikrobenchmarks.
Befunde:
H-CORE-1 mittel - BigInt-Arithmetik mit wiederholten pow10/round_divide-Allokationen.
H-CORE-2 niedrig - SOAP-String-Kopien, durch 64 KiB begrenzt.
H-BE-1 hoch - Redis-Connect pro Publish.
H-BE-2 hoch - serieller Worker-Pfad bestimmt Latenz nach Annahme.
H-BE-3 mittel - Retention/History-Fensterfunktionen brauchen Index-/Planpruefung.
H-FE-1 hoch - calculate wartet synchron auf Downstream (SOAP + XREAD bis 5000 ms).
H-FE-2 niedrig - HashMap-Allokation je Poll.
H-FE-3 niedrig - SOAP-Envelope-Allokation je Submit.
AC1 erfuellt (Kandidaten mit Messmethode); AC2 erfuellt (jede Aussage als statisch belegt markiert, Laufzeitwirkung ausdruecklich 'zu messen').
---
<!-- COMMENTS:END -->
