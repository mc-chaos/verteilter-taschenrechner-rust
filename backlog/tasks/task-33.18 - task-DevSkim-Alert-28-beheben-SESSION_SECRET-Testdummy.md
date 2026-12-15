---
id: TASK-33.18
title: '[task] DevSkim-Alert 28 beheben: SESSION_SECRET-Testdummy'
status: To Do
assignee: []
created_date: '2026-12-15 13:47'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 107000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Code-Scanning-Alert #28 (DevSkim DS173237) auf tests/tests/frontend_auth.rs:52: const SESSION_SECRET = 0123...cdef, Testdummy fuer den BFF-Session-Schluessel, kein Geheimnis. Inline-Suppression mit Begruendung, konsistent mit .github/workflows/osv-scanner.yml. Derselbe Dummy steht in Testfunktionen von services/frontend/src/auth.rs und wird mitbehandelt. Prover schreibt tests/, Smith schreibt services/frontend/src/.
<!-- SECTION:DESCRIPTION:END -->
