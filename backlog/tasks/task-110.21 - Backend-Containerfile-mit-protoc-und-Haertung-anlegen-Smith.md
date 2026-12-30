---
id: TASK-110.21
title: 'Backend: Containerfile mit protoc und Haertung anlegen (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:23:37Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.19
  - TASK-110.20
references:
  - docs/SPECS.md
  - docs/security.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: chore
ordinal: 249000
workflow_history:
  - at: '2026-12-29T01:23:38Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: services/backend/Containerfile und zugehoerige Backend-Builddateien. Erstellt ein reproduzierbares Multi-Stage-Containerfile mit protoc; gepinnten Versionen; non-root-Laufzeit; Read-only-Haertung und ohne Secrets im Image. Verifiziert den Build lokal und dokumentiert den Nachweis im Task. Testart: Container-Build und smoke-checks.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 services/backend/Containerfile baut das Backend reproduzierbar mit protoc und gepinnten Versionen
- [ ] #2 Container laeuft als non-root mit Read-only-Haertung und ohne Secrets im Image
- [ ] #3 Der Build ist lokal verifiziert und im Task belegt
<!-- AC:END -->
