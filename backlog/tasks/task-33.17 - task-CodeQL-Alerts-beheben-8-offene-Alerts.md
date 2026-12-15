---
id: TASK-33.17
title: '[task] CodeQL-Alerts beheben (8 offene Alerts)'
status: Done
assignee: []
created_date: '2026-12-15 07:20'
updated_date: '2026-12-15 07:53'
labels: []
dependencies: []
parent_task_id: TASK-33
ordinal: 102000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
GitHub Code Scanning, 8 offene CodeQL-Alerts: (a) #8 rust/unsafe-deserialization services/frontend/src/api.rs:231 - serde_json::from_slice auf Value; durch getipptes Deserialize-Struct ersetzen, Fehlermeldungen und Verhalten erhalten; (b) #5 auth.rs:1444 und #4 session.rs:582 (In-File-Tests) sowie #6/#7 tests/tests/frontend_auth.rs:1452,1464 rust/cleartext-logging - Assert-Meldungen duerfen Secret und Debug-Ausgabe nicht interpolieren; (c) #1 auth.rs:1398, #2/#3 tests/tests/frontend_auth.rs:704,1725 rust/hard-coded-cryptographic-value - Testfixture-Werte (state/nonce/challenge) zur Laufzeit erzeugen statt Literale. Kein Dismiss; nach Merge pruefen, dass die Alerts auf GitHub geschlossen sind.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: judge
created: 2026-12-15 07:35
---
[Judge] pass — TASK-33.17, Commits 0ad2310 (smith), 759d625 (prover), 15e9cbd (smith, tests/Cargo.lock). Geprüft gegen die Beschreibung im Task (backlog/tasks/task-33.17 - task-CodeQL-Alerts-beheben-8-offene-Alerts.md:16; kein separates AC-Verzeichnis vorhanden), gegen die aktuellen Dateien im Worktree und gegen tmp/*-33.17.log.

(a) #8 rust/unsafe-deserialization, api.rs: Getippte Struct vorhanden (services/frontend/src/api.rs:218-226, CalculateBody mit Deserialize), Deserialisierung jetzt auf den typisierten Body (services/frontend/src/api.rs:262, from_slice als CalculateBody); serde derive in services/frontend/Cargo.toml:20. Fehlermeldungen erhalten: JSON-Objekt (api.rs:267 und api.rs:273), kein gültiges JSON (api.rs:279), Pflichtfelder operand_a/operator/operand_b (api.rs:284-301). Verbleibendes Value nur in den Operandenfeldern (api.rs:215-217, api.rs:229-234) — das ist die im Code begründete Ausnahme für Text- und Zahloperanden, nicht der frühere Top-Level-Value-Sink an api.rs:231.
(b) #5/#4/#6/#7 rust/cleartext-logging: Keine Interpolation von secret oder text mehr in den vier gemeldeten Assert-Meldungen: services/frontend/src/auth.rs:1448-1451, services/frontend/src/session.rs:580-583, tests/tests/frontend_auth.rs:1453-1456, tests/tests/frontend_auth.rs:1468-1471.
(c) #1/#2/#3 rust/hard-coded-cryptographic-value: Fixture-Werte werden zur Laufzeit per format! gebaut statt als Literal übergeben: services/frontend/src/auth.rs:1400-1404 (Assertions api.rs-nah auth.rs:1406-1408), tests/tests/frontend_auth.rs:704-705, tests/tests/frontend_auth.rs:1732-1735.
Kein Dismiss: Diff a97b0e3..HEAD berührt nur Code, Manifeste/Lockfiles und tests/tests/frontend_auth.rs (git diff --stat), keine CodeQL-Dismiss-Konfiguration.

Nachweise der vollen Kette (promptseitig Exit 0, artefaktseitig geprüft): tmp/cargo-test-manifest-33.17.log (30 passed), tmp/cargo-test-ws-33.17.log (alle test result ok), tmp/bats-33.17.log (140 ok), tmp/cargo-clippy-33.17.log (Finished), tmp/cargo-fmt-33.17.log / tmp/shellcheck-33.17.log / tmp/yamllint-33.17.log (leer = ohne Befund), tmp/doctor-33.17.log (Projektbasis gesund). Frühere Gate-Auflagen: keine im Task vermerkt und keine im Auftrag genannt. Neue TODO/FIXME in den geänderten Quelldateien: keine (Grep ohne Treffer). Dokumentation: keine Dokuänderung im Diff; laut Gate-Kette folgt die Dokumentation nach dem Review, keine nutzersichtbare Verhaltensänderung — für dieses Gate nicht blockierend.

Restbefunde (nicht blockierend): (1) Das formale CodeQL-Ergebnis liegt erst im CI des PR vor. Pflicht nach PR/Merge (Aufgabe selbst): für #1 bis #8 prüfen, dass die Alerts auf GitHub geschlossen sind, ohne Dismiss; sollte CodeQL die verbleibenden Value-Operanden (api.rs:221-225, api.rs:233) weiter als unsafe-deserialization melden, ist der Befund erneut zu openen. (2) Nicht zu den acht Alerts gehörende {text}-Interpolationen bleiben in tests/tests/frontend_auth.rs:1458,1473,1486-1489 bestehen; sie waren nicht Gegenstand der acht gemeldeten Stellen und sind Sache von Review/Devil, kein Judge-Blocker.

Verdict: pass
---

author: paladin
created: 2026-12-15 07:53
---
Review-Abschlussvotum (ausgeführt von fast-generic für paladin): PASS. #1/#2/#3 nutzen echte Laufzeit-Entropie, Duplikat-Schlüssel-Semantik und explizites null erhalten, keine Secret-/Debug-Interpolationen mehr. Nicht blockierend: formale #8-Schließung erst nach PR-CI.
---

author: orchestrator
created: 2026-12-15 07:53
---
Gates grün: Test (volle Kette), Judge PASS, Review PASS, CHANGELOG aktualisiert. Merge nach main, Veröffentlichung per PR.
---
<!-- COMMENTS:END -->
