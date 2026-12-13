---
id: TASK-26
title: >-
  Mensch: Host-Schreibzugriff auf .github/workflows freigeben oder CI-Ausnahme
  dokumentieren
status: To Do
assignee:
  - Mensch
created_date: '2026-12-13 14:53'
labels: []
dependencies: []
ordinal: 58000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
F-29 (apt-Pakete im CI-Workflow ungepinnt) und F-30 (Workflow-Header nennt Inaktivität nicht) sind als Patch vorbereitet (tmp/ci-proposed.yml, yamllint-grün), aber der Host verweigert Schreibzugriff auf .github/workflows/ci.yml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Entweder hat warden Schreibzugriff auf .github/workflows/ci.yml und F-29/F-30 werden umgesetzt
- [ ] #2 Oder docs/quality.md dokumentiert eine begründete Ausnahme
<!-- AC:END -->
