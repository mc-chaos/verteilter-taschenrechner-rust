---
id: TASK-60
title: 'Nginx: Rate-Limit fuer /auth/v1 ergaenzen'
status: Done
assignee: []
created_date: '2026-12-17 21:12'
updated_date: '2026-12-18 16:32'
labels: []
dependencies: []
references:
  - docs/security.md
type: enhancement
ordinal: 181000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 limit_req fuer /auth/v1 definiert und otp_resend abgedeckt
- [x] #2 Rauthy-Login bleibt unter normaler Last unveraendert erreichbar
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-18 16:32
---
auth_limit Zone (60r/s) und limit_req burst=60 nodelay in /auth/v1 Location ergaenzt; AC1 und AC2 erfuellt.
---
<!-- COMMENTS:END -->
