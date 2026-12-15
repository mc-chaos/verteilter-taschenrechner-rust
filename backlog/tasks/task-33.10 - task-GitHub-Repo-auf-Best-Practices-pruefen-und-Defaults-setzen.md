---
id: TASK-33.10
title: '[task] GitHub-Repo auf Best Practices pruefen und Defaults setzen'
status: Done
assignee: []
created_date: '2026-12-14 20:50'
updated_date: '2026-12-14 21:01'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 94000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Das oeffentliche Upstream-Repo (mc-chaos/verteilter-taschenrechner-rust) hat bisher nur .github/workflows/ci.yml. Pruefen: Default-Branch, Branchschutz, Beschreibung/Topics, Issue-/PR-Templates, SECURITY.md, Dependabot, Secret Scanning, Merge-Strategie. Repo-Dateien via Lane, GitHub-Einstellungen via gh CLI (falls vorhanden/authentifiziert) oder als manuelle Checkliste fuer den Menschen.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 21:01
---
GitHub-Defaults gesetzt: Topics, Delete-Branch-on-Merge, Merge-Commit an/Squash+Rebase aus, Secret Scanning + Push Protection, main-Schutz gegen Force-Push/Loeschen, sha_pinning_required=true. CI-Kommentar korrigiert. Bats-Setup ohne tmp/ repariert (4 Dateien).
---
<!-- COMMENTS:END -->
