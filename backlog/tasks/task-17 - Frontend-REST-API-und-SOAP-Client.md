---
id: TASK-17
title: 'Frontend: REST-API und SOAP-Client'
status: In Progress
assignee: []
created_date: '2026-12-12 14:31'
updated_date: '2026-12-12 15:31'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 17000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 POST /api/calculate vergibt eine UUIDv4 und ruft das Backend per SOAP 1.1 mit SOAPAction auf
- [ ] #2 Der SOAP-Client nutzt Connect-Timeout 1 s und Read-Timeout 2 s
- [ ] #3 Das Ergebnis wird per XREAD COUNT 1 BLOCK 5000 gelesen; Timeout ergibt 504
- [ ] #4 Redis-Fehler und Fehler-Events ergeben 502 mit den spezifizierten Meldungen
- [ ] #5 SOAP-Client-Fault ergibt 422 mit der spezifizierten Meldung
- [ ] #6 GET /api/history liest die zehn neuesten Eintraege aus PostgreSQL in der spezifizierten Feldreihenfolge
- [ ] #7 GET /api/health liefert die acht Felder in der spezifizierten Reihenfolge und 200 nur bei erreichbarer DB und Redis
- [ ] #8 GET /healthz liefert 200 mit status ok
- [ ] #9 Das OTLP-Gateway bietet traps metrics logs mit 256-KiB-Limit und den spezifizierten Statuscodes
- [ ] #10 TCP-Relay auf Port 4317 zum Collector
- [ ] #11 Ungebundene Dienste ergeben 503 mit der spezifizierten Meldung
- [ ] #12 scripts/cargo.sh test --workspace ist gruen
<!-- AC:END -->
