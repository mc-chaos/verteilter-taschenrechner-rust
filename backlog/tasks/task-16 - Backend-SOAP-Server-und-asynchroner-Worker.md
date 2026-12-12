---
id: TASK-16
title: 'Backend: SOAP-Server und asynchroner Worker'
status: In Progress
assignee: []
created_date: '2026-12-12 14:31'
updated_date: '2026-12-12 14:58'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 16000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 POST /ws/calculator gibt bei gueltigem Request HTTP 202 mit SubmitCalculationResponse status accepted zurueck
- [ ] #2 GET /ws/calculator.wsdl liefert 200 text/xml
- [ ] #3 GET /healthz liefert 200 mit status ok
- [ ] #4 Der Worker berechnet mit calc-core und committet zuerst in PostgreSQL bevor er den Redis-Stream publiziert
- [ ] #5 Redis-Schreiben nutzt XADD mit MAXLEN 1 exakt und EXPIRE 60 in einer Pipeline
- [ ] #6 WORKER_MAX_CONCURRENCY (Standard 16) und WORKER_MAX_PENDING (Standard 128) begrenzen die Arbeit; bei vollem Pending-Limit gibt es HTTP 503 mit soapenv:Server-Fault
- [ ] #7 Ein Berechnungs- oder DB-Fehler publiziert ein Fehler-Event
- [ ] #8 Beim Shutdown werden laufende Tasks abgewartet
- [ ] #9 Integrationstests nutzen deterministische Fakes fuer DB und Redis
- [ ] #10 scripts/cargo.sh test --workspace ist gruen
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scope-Entscheidung des Orchestrators (nach Judge-Gate): Die ACs bleiben verbindlich. Die zuerst gelieferte Kernschicht (domain/ports/worker/server, synchron) wird in diesem Task erweitert um: async Traits, axum-Router (POST /ws/calculator, GET /ws/calculator.wsdl, GET /healthz), PostgreSQL-Store und Redis-Publisher als Adapter, Konfiguration über WORKER_MAX_CONCURRENCY (Default 16) und WORKER_MAX_PENDING (Default 128), Semaphore-begrenzte Worker-Parallelität und Graceful Shutdown. Fehler-Event nutzt detail=Berechnung fehlgeschlagen (SPECS §5).
<!-- SECTION:NOTES:END -->
