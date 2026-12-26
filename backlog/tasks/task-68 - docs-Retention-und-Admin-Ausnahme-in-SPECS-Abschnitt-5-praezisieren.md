---
id: TASK-68
title: 'docs: Retention und Admin-Ausnahme in SPECS Abschnitt 5 praezisieren'
status: Done
assignee: []
created_date: '2026-12-17 21:14'
updated_date: '2026-12-18 17:14'
labels: []
dependencies: []
references:
  - docs/SPECS.md
type: docs
ordinal: 189000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Admin-Eintraege bleiben ungetrimmt und die Retention je Nutzer ist eindeutig beschrieben
- [x] #2 Die Formulierung deckt sich mit postgres_store.rs
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: documenter
created: 2026-12-18 17:14
---
SPECS Abschnitt 5 nach Ist-Zustand praezisiert: user-Retention trimmt je owner_sub auf die neuesten 10 Zeilen in derselben Transaktion vor dem Commit (postgres_store.rs, retention_user.sql); widerspruechliche Aussage 'Retention nur fuer Anzeige' entfernt und von den Anzeigegrenzen (10 eigen, Union max 30) getrennt; Admin ist von Advisory-Lock und Loeschlauf ausgenommen (kein Cleanup-Job); V2-Alt-Eintraege ohne Eigentuemer erhalten den Admin-sub und unterliegen nicht der user-Retention. Offener Feinkonzept-Punkt: Cleanup-Job ohne sub und verbindliche Lock-Schluesselwahl (aktuell hashtextextended(owner_sub, 0)).
---
<!-- COMMENTS:END -->
