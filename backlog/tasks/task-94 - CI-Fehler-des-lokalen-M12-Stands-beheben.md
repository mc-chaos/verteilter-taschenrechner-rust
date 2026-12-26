---
id: TASK-94
title: CI-Fehler des lokalen M12-Stands beheben
status: Done
assignee: []
created_date: '2026-12-25T22:28:23Z'
updated_date: '2026-12-26T01:30:44Z'
field_updated_at:
  status: '2026-12-26T01:30:44.677Z'
  content: '2026-12-26T01:30:44.677Z'
labels: []
dependencies: []
type: bug
ordinal: 215000
workflow_history:
  - at: '2026-12-25T22:28:23Z'
    status: To Do
  - at: '2026-12-26T01:30:44Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3]}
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
- [x] #1 docs/architecture.md verlinkt auf einen existierenden SPECS-Anker (Relative-Link-Check gruen)
- [x] #2 CI-Secret-Scan (gitleaks) laeuft im Workflow erfolgreich (kein 'unknown command git')
- [x] #3 scripts/leaf-renewal-metrics.sh laeuft unter ubuntu /bin/sh (dash) und die bats-Tests TASK-62 sind gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: fast-generic
created: 2026-12-26T01:30:44Z

---

CI-Fehler behoben: (1) docs/architecture.md auf existierenden Anker #postgresql-schema-und-retention korrigiert (4c54e55); (2) .github/workflows/ci.yml laedt gepinnte gitleaks-8.30.1-Release-Binary mit SHA-256 statt apt (c80fd21); (3) scripts/leaf-renewal-metrics.sh nutzt set -eu statt set -euo pipefail (dash-kompatibel) (4c64a05). Lokal gruen: check-relative-links, shellcheck, sh -n, bats leaf_renewal_metrics, yamllint.

---
<!-- COMMENTS:END -->
