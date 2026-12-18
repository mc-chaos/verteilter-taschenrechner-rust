---
id: TASK-73
title: Stream-Fehlercodes unterscheiden (Rechen- vs. Publikationsfehler)
status: Done
assignee: []
created_date: '2026-12-17 21:15'
updated_date: '2026-12-18 18:00'
labels: []
dependencies: []
references:
  - services/backend/src/ports.rs
type: enhancement
ordinal: 194000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 error_code wird im Frontend ausgewertet
- [x] #2 Die Redis-Feldreihenfolge aus SPECS Abschnitt 5 bleibt unveraendert
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-18 18:00
---
Stream-Fehlercodes unterscheiden jetzt Rechen- und Publikationsfehler (StreamErrorKind, error_code je Fehlerart, PublicationErrorEvent); Frontend wertet den error_code in getrennte Outcomes aus. SPECS-Reihenfolge unveraendert. Belegt durch tests/tests/stream_error_kinds.rs (vorher RED, jetzt gruen); Workspace-Tests, fmt und clippy gruen.
---
<!-- COMMENTS:END -->
