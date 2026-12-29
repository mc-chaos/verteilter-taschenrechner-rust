---
id: TASK-110.33
title: 'WebUI-TLS: Leaf-Ausstellung mit step-ca und Renewal implementieren (Smith)'
status: To Do
assignee: []
created_date: '2026-12-29T01:39:49Z'
labels: []
milestone: m-1
dependencies:
  - TASK-110.32
references:
  - docs/SPECS.md
  - docs/security.md
documentation:
  - docs/SPECS.md
parent_task_id: TASK-110
priority: high
type: feature
ordinal: 261000
workflow_history:
  - at: '2026-12-29T01:39:50Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: smith. Schreibbereich: services/webui/entrypoint.sh; services/webui/Containerfile. Implementiert Leaf-Ausstellung via step-ca mit SANs localhost/webui; Renewal-Daemon und Nginx-Reload. TLS-Zertifikat aus step-ca; Fehler sichtbar ohne stillen Fallback. Testart: WebUI-TLS Bats; Certificate-Pruefung.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Leaf-Zertifikat wird per step-ca mit SANs localhost und webui ausgestellt
- [ ] #2 Renewal-Daemon und Nginx-Reload sind implementiert
- [ ] #3 Fehler sind sichtbar und es gibt keinen stillen Fallback
- [ ] #4 TLS-Zertifikat stammt aus step-ca
<!-- AC:END -->
