---
id: TASK-40
title: '[task] OSV-Scanner inline statt Reusable Workflow'
status: Done
assignee: []
created_date: '2026-12-15 09:21'
updated_date: '2026-12-15 09:31'
labels: []
dependencies: []
ordinal: 104000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
scan-pr blockt, weil der google/osv-scanner-action Reusable Workflow intern ungepinnte Actions (upload-artifact@v4) nutzt; unser Caller ist bereits SHA-gepinnt. Loesung: OSV-Scan inline im Workflow ausfuehren (gepinnter Scanner, SARIF-Erzeugung, SHA-gepinnte Upload-Action), Verhalten des Scans (PR + woechentlich) erhalten, yamllint-konform. Danach PR #5 erneut pruefen und bei Gruen mergen.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 09:31
---
OSV-Scan inline mit gepinntem Scanner und SHA-gepinnten Actions; CodeQL #10 nach Mensch-Entscheid als False Positive dismissed. Volle Kette gruen.
---
<!-- COMMENTS:END -->
