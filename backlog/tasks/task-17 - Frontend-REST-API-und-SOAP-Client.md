---
id: TASK-17
title: 'Frontend: REST-API und SOAP-Client'
status: Done
assignee: []
created_date: '2026-12-12 14:31'
updated_date: '2026-12-12 17:02'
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
- [x] #1 POST /api/calculate vergibt eine UUIDv4 und ruft das Backend per SOAP 1.1 mit SOAPAction auf
- [x] #2 Der SOAP-Client nutzt Connect-Timeout 1 s und Read-Timeout 2 s
- [x] #3 Das Ergebnis wird per XREAD COUNT 1 BLOCK 5000 gelesen; Timeout ergibt 504
- [x] #4 Redis-Fehler und Fehler-Events ergeben 502 mit den spezifizierten Meldungen
- [x] #5 SOAP-Client-Fault ergibt 422 mit der spezifizierten Meldung
- [x] #6 GET /api/history liest die zehn neuesten Eintraege aus PostgreSQL in der spezifizierten Feldreihenfolge
- [x] #7 GET /api/health liefert die acht Felder in der spezifizierten Reihenfolge und 200 nur bei erreichbarer DB und Redis
- [x] #8 GET /healthz liefert 200 mit status ok
- [x] #9 Das OTLP-Gateway bietet traps metrics logs mit 256-KiB-Limit und den spezifizierten Statuscodes
- [x] #10 TCP-Relay auf Port 4317 zum Collector
- [x] #11 Ungebundene Dienste ergeben 503 mit der spezifizierten Meldung
- [x] #12 scripts/cargo.sh test --workspace ist gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-12 17:02
---
Test-Gate PASS auf d0bc905: fmt Exit 0, clippy Exit 0, test --workspace Exit 0 (3 passed), test --manifest-path tests/Cargo.toml Exit 0 (101 passed: backend_contract 22, decimal 8, frontend_contract 31, operand 15, smoke 1, soap_protocol 24). Arbeitsbaum vor/nach sauber, HEAD unverändert. [CLI-Aufruf durch fast-generic]
---

author: judge
created: 2026-12-12 17:02
---
Judge-Gate pass: alle 12 Abnahmekriterien einzeln gegen Code und Nachweise belegt (Verdikt an 1ed0ac9; Endstand durch Test-Gate d0bc905 bestätigt). [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 17:02
---
Devil-Gate pass nach Nachprüfung: Redis-Pool mit 32 Verbindungen (SPECS §5), getrennte Connect-/Read-Timeouts, keine neuen Blocker. Befund DB-Fehlerformat: Spec-Lücke, kein Verstoß. [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 17:02
---
Review-Gate pass auf d0bc905: SOAP-Fehler-Body auf 64 KiB gekappt und UTF-8-sicher, dynamische JSON-Werte über serde_json, keine expect/unwrap in Response-Buildern, Abbruch bei leerem Chunk über ChunkSource. [CLI-Aufruf durch fast-generic]
---

author: chronicler
created: 2026-12-12 17:02
---
Doku-Gate: CHANGELOG.md um Frontend-Service und SOAP-Body-Fix ergänzt; README.md und docs/ beschreiben bereits den Ist-Zustand. [CLI-Aufruf durch fast-generic]
---
<!-- COMMENTS:END -->
