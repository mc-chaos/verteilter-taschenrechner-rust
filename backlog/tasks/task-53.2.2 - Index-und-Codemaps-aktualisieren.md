---
id: TASK-53.2.2
title: Index und Codemaps aktualisieren
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-18 07:26'
labels: []
dependencies: []
references:
  - codemap.md
parent_task_id: TASK-53.2
type: docs
ordinal: 159000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/index.md listet jede Doku-Datei
- [x] #2 codemap.md entspricht der Verzeichnisstruktur
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-18 07:26
---
Bestandsaufnahme im Worktree: docs/index.md listet alle 32 docs/*.md (keine fehlenden Eintraege). codemap.md deckt alle acht Top-Level-Verzeichnisse ab (backlog, config, crates, docs, scripts, services, src, tests; backlog/docs/tests stehen im Text 'Directories ohne eigene Codemap'). 16 Codemap-Dateien sind getrackt (Wurzel plus config, scripts, crates, crates/calc-core, crates/calc-core/src, src, services und die Service-Unterbaeume); tests/codemap.md fehlt bewusst. Keine Korrektur noetig, kein Merge.
---
<!-- COMMENTS:END -->
