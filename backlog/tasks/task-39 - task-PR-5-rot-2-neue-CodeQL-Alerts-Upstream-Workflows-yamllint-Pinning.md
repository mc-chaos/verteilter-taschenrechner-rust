---
id: TASK-39
title: '[task] PR #5 rot: 2 neue CodeQL-Alerts, Upstream-Workflows yamllint/Pinning'
status: Done
assignee: []
created_date: '2026-12-15 08:03'
updated_date: '2026-12-15 08:29'
labels: []
dependencies: []
ordinal: 103000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PR #5 (M11/task-33.17-pr) hat rote Checks: (a) CodeQL #10 rust/unsafe-deserialization services/frontend/src/api.rs:287 - from_slice in den Value-basierten CalculateBody; Operanden/Operator ohne Value als eigene Enum deserialisieren, Meldungen/Statuscodes erhalten; (b) CodeQL #9 rust/hard-coded-cryptographic-value tests/tests/frontend_auth.rs:256 - vec![0u8; len] als Nonce-Puffer; read_to_end in leeren Vec nutzen; (c) upstream-Workflows .github/workflows/devskim.yml und osv-scanner.yml sind nicht yamllint-konform und ihre Actions nicht SHA-gepinnt (Policy-Blocker DevSkim/scan-pr). Nach Fixes PR #5 erneut pruefen und bei Gruen mergen.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: judge
created: 2026-12-15 08:16
---
[Judge] pass — TASK-39, Commits 504f676 (warden), 618e26d (smith), db77433 (prover), 6e91ce2 (backlog), HEAD db77433 im Worktree worktrees/M11/task-39-pr5-fixes. Geprueft gegen die Beschreibung (backlog/tasks/task-39 - task-PR-5-rot-2-neue-CodeQL-Alerts-Upstream-Workflows-yamllint-Pinning.md:15; keine formalen AC definiert, Kriterien (a)-(c) aus der Beschreibung abgeleitet), die aktuellen Dateien und tmp/*-39.log.

(a) CodeQL #10 rust/unsafe-deserialization: Muster beseitigt. Kein serde_json::Value mehr in services/frontend/src/api.rs (Import nur json, Number in api.rs:15); eigene Enums JsonOperand (api.rs:219-226, Deserialize api.rs:228ff.) und JsonOperator (api.rs:308) deserialisieren Operanden/Operator ohne Value; CalculateBody traegt Option<JsonOperand>/Option<JsonOperator> (api.rs:388-392), Deserialisierung via serde_json::from_slice als CalculateBody (api.rs:457). Meldungen/Statuscodes erhalten: ungueltiges JSON 422 (api.rs:465-470), nicht-Objekt 422 (api.rs:459-464), Pflichtfelder 422 (api.rs:473-490), InvalidOperator 422 (api.rs:492-502), Operandenfehler 422 (api.rs:505-516), parse_operand unveraendert Bool->BoolOperand und Null/Array/Object->UnsupportedOperand (api.rs:900-912).
(b) CodeQL #9 rust/hard-coded-cryptographic-value: Muster beseitigt. random_hex nutzt Vec::with_capacity(len) statt vec![0u8; len], liest per take(len).read_to_end aus /dev/urandom und prueft die Laenge (tests/tests/frontend_auth.rs:256-262).
(c) Upstream-Workflows yamllint/Pinning: devskim.yml alle drei Actions SHA-gepinnt mit Versionskommentar (.github/workflows/devskim.yml:26,29,32) und branches: ["main"] ohne Leerzeichen (devskim.yml:10,12); osv-scanner.yml beide reusable workflows SHA-gepinnt (osv-scanner.yml:35,46), branches vereinheitlicht (osv-scanner.yml:16,18,22), lange uses-Zeilen per yamllint disable-line ausgenommen (osv-scanner.yml:33-35,44-46). Grep uses: in beiden Dateien ohne unpinned Tag (@v...).

Nachweise (Artefakte geprueft): tmp/cargo-fmt-39.log leer, tmp/cargo-clippy-39.log Finished (-D warnings laut Auftrag), tmp/cargo-test-ws-39.log alle test result ok, tmp/cargo-test-manifest-39.log 30 passed, tmp/bats-39.log 140 ok, tmp/shellcheck-39.log und tmp/yamllint-39.log leer, tmp/doctor-39.log gesund. Fruehere Gate-Auflagen: keine im Task vermerkt. Neue TODO/FIXME im Diff: keine. Dokumentation: keine Doku-/CHANGELOG-Aenderung im Diff (git diff 4781109..HEAD nur Workflows, api.rs, frontend_auth.rs, Taskdatei); keine nutzersichtbare Verhaltensanderung, Doku folgt laut Gate-Kette nach Review, fuer dieses Gate nicht blockierend.

Restbefunde (nicht blockierend): (1) Das formale CodeQL-/Policy-Ergebnis kommt erst aus dem PR-CI; laut Auftrag ist es dort zu pruefen, ebenso der letzte Satz der Beschreibung (PR #5 erneut pruefen und bei Gruen mergen) - sollte CodeQL oder die Pinning-Policy die neuen Muster (from_slice in CalculateBody api.rs:457, SHA-Pins devskim.yml:26-32) weiter melden, ist der Befund erneut zu oeffnen. (2) Ob die SHA-Pins exakt den kommentierten Versionen entsprechen (z. B. devskim.yml:29 v1.0.16, devskim.yml:32 v3.39.7), ist lokal nicht verifizierbar und erst durch den Upstream-Check im PR-CI bestaetigt.

Verdict: pass
---

author: orchestrator
created: 2026-12-15 08:29
---
Gates gruen: volle Kette, Judge PASS, Review PASS. PR #5 wird aktualisiert.
---
<!-- COMMENTS:END -->
