---
id: TASK-51.1.2
title: Datenfluss inklusive Fehlerpfade pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:36'
updated_date: '2026-12-17 20:49'
labels: []
dependencies: []
references:
  - docs/data-flow.md
parent_task_id: TASK-51.1
type: task
ordinal: 147000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Erfolgspfad REST bis XREAD Schritt fuer Schritt belegt
- [x] #2 Timeout und DB- und Stream-Fehlerpfad gegen data-flow.md geprueft
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 20:49
---
Read-only-Analyse des Datenflusses gegen docs/data-flow.md mit Datei:Zeile-Beleg je Schritt.
Erfolgspfad (12 Schritte): WebUI POST /api/calculate (api.rs:194) -> Validierung (api.rs:457-516) -> UUID (api.rs:531) -> SOAP (soap_client.rs:49-98) -> Backend handle_soap (server.rs:90-111) -> 202 (server.rs:110) -> Worker (worker.rs:161-219) -> DB-Commit (postgres_store.rs:61-132) -> Redis XADD (redis_publisher.rs:199-203) -> XREAD (redis_reader.rs:66-78) -> Parse (redis_reader.rs:83-102) -> JSON-Antwort (api.rs:622-631).
Fehlerpfade belegt: Timeout 504 (api.rs:637-640); DB-Fehler 502 (worker.rs:193-197, api.rs:641-644); Stream-Lesefehler 502 (redis_reader.rs:73-77, api.rs:641-644); SOAP-Transport 502 (soap_client.rs:69-72, api.rs:596-601); Backend status=error (worker.rs:179-218).
Befunde:
F1 hoch - Wartefenster 5000 ms ohne Rueckmeldung (api.rs:605-645).
F2 mittel - Publish nach DB-Commit fehlgeschlagen: DB-Eintrag bleibt ohne Stream-Ergebnis (worker.rs:210-218).
F3 mittel - SOAP-Client-Fault vs Transport nicht klar getrennt (soap_client.rs:74-98).
F4 niedrig - Semaphore-Permit wird waehrend des gesamten Prozesses gehalten (worker.rs:166-170).
F5 niedrig - set_status im Error-Fallback kann den urspruenglichen Fehler verdecken (worker.rs:302-311).
F6 mittel - Shutdown wartet ohne Deadline auf laufende Tasks (worker.rs:320-325).
F7 niedrig - MAXLEN 1 und EXPIRE 60 koennen den Eintrag vor XREAD verwerfen (redis_publisher.rs:117-131).
F8 hoch - Crash nach 202 vor Worker-Start: Frontend merkt es erst beim Timeout (server.rs:103-108).
F9 mittel - Frontend unterscheidet Rechen- und Publikationsfehler nicht (ports.rs:208-222, redis_reader.rs:136-152).
F10 niedrig - Pending-Permit bereits vor Compute reserviert (worker.rs:335-351).
Nicht geprueft: Runtime unter echten Fehlerbedingungen, SOAP-Fault-Mapping in allen Grenzfaellen, Redis-Last, Migrationen auf Nicht-Leer-DB, Auth-Flow bei Fehlerpfaden, Telemetrie der Fehlerpfade.
AC1 und AC2 erfuellt.
---
<!-- COMMENTS:END -->
