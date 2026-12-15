---
id: TASK-38
title: >-
  [task] Weitere GitHub-Workflows: Dependency Review, CodeQL, Workflow-Lint,
  Caching, Release
status: Done
assignee: []
created_date: '2026-12-15 07:35'
updated_date: '2026-12-15 13:36'
labels: []
dependencies: []
ordinal: 102000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Vorschlaege des Orchestrators, vom Menschen freigegeben. Umsetzen in dieser Reihenfolge: (1) dependency-review.yml fuer PRs; (2) codeql.yml als versionierter Workflow (SHA-gepinnt, security-extended, woechentlich + PR) statt Default-Setup; (3) Workflow-Lint actionlint und zizmor als CI-Job; (4) Caching im ci.yml fuer das Rust-Toolchain-Image bzw. die Cargo-Registry; (5) release.yml bei Tag vX.Y.Z mit Tests, Build und gh release create mit CHANGELOG-Abschnitt; (6) dependabot.yml fuer github-actions und cargo (woechentlich). Alle Actions per Commit-SHA pinnen, minimale Permissions, keine Secrets. E2E und Deployment bleiben bewusst aussen vor.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 13:36
---
Umgesetzt und geprueft: codeql.yml, dependency-review.yml, workflow-lint.yml (actionlint+zizmor), release.yml, Cargo-Cache in ci.yml. dependabot.yml als Folgetask ausgelagert (Host-Schreibrecht noch nicht wirksam). Volle Kette gruen.
---
<!-- COMMENTS:END -->
