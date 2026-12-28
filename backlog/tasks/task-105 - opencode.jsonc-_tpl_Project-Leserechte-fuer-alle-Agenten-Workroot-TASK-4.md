---
id: TASK-105
title: 'opencode.jsonc: _tpl_Project-Leserechte fuer alle Agenten (Workroot TASK-4)'
status: To Do
assignee: []
created_date: '2026-12-28T14:55:44Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 223000
workflow_history:
  - at: '2026-12-28T14:55:44Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Workroot TASK-4 (ausdrueckliche Freigabe des Menschen): In opencode.jsonc unter agents.<id>.permissions am Ende jeder Agentenliste (letzte Regel gewinnt) fuer alle vorhandenen Agenten vier Regeln anhaengen: external_directory allow auf ~/opencode/opencode-slim-test/_tpl_Project/*; edit deny, write deny, apply_patch deny auf ~/opencode/opencode-slim-test/_tpl_Project/*. Wirkung: Alle Agenten des Projekts duerfen _tpl_Project lesen (ohne Security-Freigabeanfrage); Schreiben/Aendern bleibt fuer alle gesperrt (auch documenter/chronicler mit edit * allow und orchestrator mit write allow); read-/env-Regeln und Shell-Regeln unveraendert; _tpl_Project nicht anfassen. Reload-Gate beachten und in der Rueckmeldung nennen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 opencode.jsonc enthaelt unter agents.<id>.permissions fuer alle vorhandenen Agenten (8) am Listenende die vier Regeln: external_directory allow, edit deny, write deny, apply_patch deny fuer ~/opencode/opencode-slim-test/_tpl_Project/*; uebrige Regeln und JSONC bleiben gueltig
- [ ] #2 Tests/Belege: bats-Test pinnt die vier Regeln am Ende aller Agentenlisten (Last-Match-Wins) und sichert unveraenderte read-/env-/Shell-Regeln; JSONC-Validierung und Pruefung, dass Lesen aus _tpl_Project erlaubt und Schreiben gesperrt ist
- [ ] #3 Doku/CHANGELOG nachgezogen (Ist-Zustand der Berechtigungen), Reload-Gate im Ergebnis benannt
- [ ] #4 Gates gruen (Test, Judge, Devil/Review, Doku), Branch/PR/CI/Merge --no-ff, Main-Sync 0 0, Worktree/Branch aufgeraeumt, Rueckmeldung an Workroot mit PR/Merge/Sync/Beleg
<!-- AC:END -->
