---
id: TASK-77
title: 'CI: Secret-Scan der lokalen Hooks in die Workflows uebernehmen'
status: Done
assignee: []
created_date: '2026-12-17 21:17'
updated_date: '2026-12-18 16:19'
labels: []
dependencies: []
references:
  - .github/workflows/ci.yml
type: enhancement
ordinal: 198000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Der Scan entspricht dem pre-commit-Hook
- [x] #2 Ein eingeschleustes Test-Secret laesst den Job rot werden
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: fast-generic
created: 2026-12-18 16:19
---
Secret-Scan ist bereits in lokale Hooks (.githooks/hooks/pre-commit/010-quality-checks via gitleaks) und GitHub Workflows (.github/workflows/ci.yml via secret-scan Job) integriert. Der Workflow spiegelt die lokalen Gates wider: beide Scannen mit gitleaks git --staged --redact --no-banner.
---
<!-- COMMENTS:END -->
