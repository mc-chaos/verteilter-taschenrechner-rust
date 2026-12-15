---
id: TASK-40.1
title: '[task] PR #5 Rest: OSV-Funde und DevSkim'
status: Done
assignee: []
created_date: '2026-12-15 09:39'
updated_date: '2026-12-15 09:55'
labels: []
dependencies: []
parent_task_id: TASK-40
ordinal: 105000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OSV-Scan und DevSkim blocken PR #5: (a) quick-xml@0.37.2 RUSTSEC-2026-0194/0195 (high) in Cargo.lock und tests/Cargo.lock - auf gefixte Version anheben (cargo tree -i quick-xml pruefen), Cargo.lock und tests/Cargo.lock im selben Branch synchronisieren; (b) requests@2.9.2 in .agents/skills/rf-setup/assets/examples/requirements.txt - Beispiel aktualisieren oder Scan-Pfad ausnehmen; (c) DevSkim DS173237 auf skills-lock.json (Token-Heuristik auf Hashes) - Suppression mit Begruendung oder Dismiss. Danach PR #5 erneut pruefen und bei Gruen mergen.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 09:55
---
quick-xml 0.41 (RUSTSEC gepatcht), Beispiel-Requests-Pin, DevSkim-ignore-glob fuer skills-lock. Volle Kette gruen.
---
<!-- COMMENTS:END -->
