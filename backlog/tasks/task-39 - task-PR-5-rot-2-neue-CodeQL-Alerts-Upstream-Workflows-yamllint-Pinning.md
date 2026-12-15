---
id: TASK-39
title: '[task] PR #5 rot: 2 neue CodeQL-Alerts, Upstream-Workflows yamllint/Pinning'
status: To Do
assignee: []
created_date: '2026-12-15 08:03'
labels: []
dependencies: []
ordinal: 103000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PR #5 (M11/task-33.17-pr) hat rote Checks: (a) CodeQL #10 rust/unsafe-deserialization services/frontend/src/api.rs:287 - from_slice in den Value-basierten CalculateBody; Operanden/Operator ohne Value als eigene Enum deserialisieren, Meldungen/Statuscodes erhalten; (b) CodeQL #9 rust/hard-coded-cryptographic-value tests/tests/frontend_auth.rs:256 - vec![0u8; len] als Nonce-Puffer; read_to_end in leeren Vec nutzen; (c) upstream-Workflows .github/workflows/devskim.yml und osv-scanner.yml sind nicht yamllint-konform und ihre Actions nicht SHA-gepinnt (Policy-Blocker DevSkim/scan-pr). Nach Fixes PR #5 erneut pruefen und bei Gruen mergen.
<!-- SECTION:DESCRIPTION:END -->
