---
id: TASK-58.1.2
title: Redundanz zwischen Services und Crates finden
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:10'
labels: []
dependencies: []
references:
  - crates/calc-core
parent_task_id: TASK-58.1
type: task
ordinal: 177000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Doppelte Typen und Helfer und Pfade sind aufgelistet
- [x] #2 Jeder Kandidat nennt die betroffenen Dateien
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:10
---
Read-only-Analyse auf Redundanz zwischen calc-core, frontend, backend und webui. Keine Empfehlung entfernt einen Service, ein Netz oder eine Schnittstelle.
Befunde:
R-01 mittel - Telemetrie-Grundgeruest (Histogramm, Snapshot, Span-Puffer, Mutex-State, Perzentil-Gauges) in frontend/telemetry.rs:82-283 und backend/telemetry.rs:79-320 nahezu kopiert; gemeinsamer kleiner Baustein in calc-core moeglich.
R-02 mittel - Redis-Stream-Protokollwissen doppelt: Key calc:result:<id> (redis_publisher.rs:216-219, redis_reader.rs:15-27); Feldvertrag Producer ports.rs:196-242 vs Consumer redis_reader.rs:129-154.
R-03 niedrig - Null-Divisions-Meldung/Nullpruefung mehrfach (error.rs:49-52, api.rs:35/518-520, validation.js:23/77-85, app.js:13/65-78; domain.rs:86-90).
R-04 niedrig - ISO8601-to_char-SQL in beiden DB-Adaptern wiederholt (postgres_store.rs:95/118/171/188, db_reader.rs:17/26/43/56).
R-05 niedrig - 65536 doppelt mit unterschiedlicher Semantik (SOAP-Request-Limit vs. Antwort-/Fehler-Body-Cap, soap_client.rs:23/155-191).
R-06 niedrig - Config-Loader-Muster aehnlich, aber nicht identisch (frontend config.rs:33-122, backend config.rs:69-227); Zusammenfuehren nur bei echtem gemeinsamen Helfer.
AC1 (doppelte Typen/Helfer/Pfade aufgelistet) und AC2 (Dateien je Kandidat) erfuellt.
---
<!-- COMMENTS:END -->
