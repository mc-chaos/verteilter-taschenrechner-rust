---
id: TASK-70
title: 'Worker: Publish-Fehler nach DB-Commit konsistent behandeln'
status: Done
assignee: []
created_date: '2026-12-17 21:15'
updated_date: '2026-12-18 17:24'
labels: []
dependencies: []
references:
  - services/backend/src/worker.rs
type: bug
ordinal: 191000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Ein fehlgeschlagener Redis-Publish hinterlaesst keinen unerklaerten DB-Eintrag ohne Ergebnisweg
- [x] #2 Verhalten ist durch einen Test belegt
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-18 16:16
---
Analyse: Konsistenz zwischen Worker Publish und DB Commit ist nicht gewährleistet. In process_one wird bei publish_result-Fehler kein DB-Status auf Error gesetzt (im Gegensatz zu process_one_owned), was einen unerklaerten DB-Eintrag ohne Ergebnisweg hinterlässt. Akzeptanzkriterium #1 nicht erfüllt.
---

author: smith
created: 2026-12-18 17:24
---
Publish-Fehler nach DB-Commit setzt den gespeicherten Eintrag jetzt konsistent auf error (process_one analog process_one_owned); Status-Update-Fehler werden im Rueckgabefehler gemeldet statt verschluckt. Belegt durch tests/tests/worker_publish_error.rs (vorher RED, jetzt gruen); calc-backend-Tests, fmt und clippy gruen.
---
<!-- COMMENTS:END -->
