---
id: TASK-33.17
title: '[task] CodeQL-Alerts beheben (8 offene Alerts)'
status: To Do
assignee: []
created_date: '2026-12-15 07:20'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 102000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
GitHub Code Scanning, 8 offene CodeQL-Alerts: (a) #8 rust/unsafe-deserialization services/frontend/src/api.rs:231 - serde_json::from_slice auf Value; durch getipptes Deserialize-Struct ersetzen, Fehlermeldungen und Verhalten erhalten; (b) #5 auth.rs:1444 und #4 session.rs:582 (In-File-Tests) sowie #6/#7 tests/tests/frontend_auth.rs:1452,1464 rust/cleartext-logging - Assert-Meldungen duerfen Secret und Debug-Ausgabe nicht interpolieren; (c) #1 auth.rs:1398, #2/#3 tests/tests/frontend_auth.rs:704,1725 rust/hard-coded-cryptographic-value - Testfixture-Werte (state/nonce/challenge) zur Laufzeit erzeugen statt Literale. Kein Dismiss; nach Merge pruefen, dass die Alerts auf GitHub geschlossen sind.
<!-- SECTION:DESCRIPTION:END -->
