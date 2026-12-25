---
id: TASK-94
title: CI-Fehler des lokalen M12-Stands beheben
status: To Do
assignee: []
created_date: '2026-12-25T22:28:23Z'
labels: []
dependencies: []
type: bug
ordinal: 215000
workflow_history:
  - at: '2026-12-25T22:28:23Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Drei CI-Fehler blockieren PR #30 (lokaler M12-Stand, auf upstream nie geprueft):
1) docs/architecture.md:98 verweist auf SPECS.md#postgresql-schema, aber der Anker existiert nicht (Heading: "### PostgreSQL-Schema und Retention"). Ursache: cdb9c75.
2) .github/workflows/ci.yml:163 nutzt "gitleaks git --staged --redact --no-banner"; die apt-Version auf ubuntu-24.04 kennt den Subcommand "git" nicht (Error: unknown command "git" for "gitleaks"). Ursache: 12bc94c.
3) scripts/leaf-renewal-metrics.sh hat Shebang #!/bin/sh und "set -euo pipefail" (Zeile 29); unter dash (/bin/sh auf ubuntu-24.04) scheitert das mit "Illegal option -o pipefail" und 7 bats-Tests TASK-62 schlagen fehl. Ursache: 0ed3248 (Skript) / 79a1281 (Tests).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 docs/architecture.md verlinkt auf einen existierenden SPECS-Anker (Relative-Link-Check gruen)
- [ ] #2 CI-Secret-Scan (gitleaks) laeuft im Workflow erfolgreich (kein 'unknown command git')
- [ ] #3 scripts/leaf-renewal-metrics.sh laeuft unter ubuntu /bin/sh (dash) und die bats-Tests TASK-62 sind gruen
<!-- AC:END -->
