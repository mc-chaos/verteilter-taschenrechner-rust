---
id: TASK-40
title: '[task] OSV-Scanner inline statt Reusable Workflow'
status: To Do
assignee: []
created_date: '2026-12-15 09:21'
labels: []
dependencies: []
ordinal: 104000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
scan-pr blockt, weil der google/osv-scanner-action Reusable Workflow intern ungepinnte Actions (upload-artifact@v4) nutzt; unser Caller ist bereits SHA-gepinnt. Loesung: OSV-Scan inline im Workflow ausfuehren (gepinnter Scanner, SARIF-Erzeugung, SHA-gepinnte Upload-Action), Verhalten des Scans (PR + woechentlich) erhalten, yamllint-konform. Danach PR #5 erneut pruefen und bei Gruen mergen.
<!-- SECTION:DESCRIPTION:END -->
