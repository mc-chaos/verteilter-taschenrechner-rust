---
id: TASK-78
title: 'Pruefen: .opencode vollstaendig ignorieren oder Ausnahmen dokumentieren'
status: Done
assignee: []
created_date: '2026-12-17 21:17'
updated_date: '2026-12-18 14:16'
labels: []
dependencies: []
references:
  - .gitignore
type: task
ordinal: 199000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Jede Ausnahme (plugins, commands) ist begruendet
- [x] #2 Lokale Konfiguration bleibt unversioniert
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: warden
created: 2026-12-18 14:16
---
Befund: .gitignore gibt bewusst .opencode/oh-my-opencode-slim.json, .opencode/oh-my-opencode-slim/orchestrator_append.md (und optional omoslim-free-model-config/) frei; beide sind getrackt (git ls-files). AGENTS.md Abschnitt 3 nannte nur plugins/ und commands/. Korrektur: AGENTS.md nennt jetzt alle tatsaechlichen Ausnahmen (Option A); untracken waere ein Verlust der Projektregeln und Prompt-Ergaenzung (Option B verworfen). Keine Caches/Secrets getrackt. Scoped markdownlint gruen; Merge nach main.
---
<!-- COMMENTS:END -->
