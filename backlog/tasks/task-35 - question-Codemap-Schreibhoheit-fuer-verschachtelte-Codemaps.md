---
id: TASK-35
title: '[question] Codemap-Schreibhoheit fuer verschachtelte Codemaps'
status: To Do
assignee:
  - Mensch
created_date: '2026-12-14 12:38'
labels: []
dependencies: []
ordinal: 83000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
AGENTS.md erlaubt dem Orchestrator Codemap-Dateien inkl. */codemap.md. Der Hook .githooks/hooks/commit-msg/060-role-write-scope matcht aber nur eine Verzeichnisebene (^[^/]+/codemap\.md$), daher wird services/webui/codemap.md (zwei Ebenen) fuer Role: orchestrator abgelehnt. Frage: Soll das Hook-Muster auf beliebige Tiefe erweitert werden (z. B. **/codemap.md) oder sollen verschachtelte Codemaps einer anderen Rolle gehoeren? Hook-/Berechtigungsaenderung braucht menschliche Freigabe. Zusatz: services/webui/codemap.md nennt noch Port 8080 statt TLS 8443; nach Entscheidung nachziehen.
<!-- SECTION:DESCRIPTION:END -->
