---
id: TASK-110.13
title: >-
  Restart-Cut: Dokumentation auf Restart-Status und Spec-Konsistenz bringen
  (Governance)
status: To Do
assignee: []
created_date: '2026-12-29T01:22:58Z'
labels: []
milestone: m-1
dependencies:
  - TASK-109
references:
  - docs/SPECS.md
  - docs/PROJECT.md
documentation:
  - docs/index.md
parent_task_id: TASK-110
priority: high
type: docs
ordinal: 241000
workflow_history:
  - at: '2026-12-29T01:22:59Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: governance. Schreibbereich: docs/; README.md; CHANGELOG.md; SECURITY.md; .agents/; CLAUDE.md. Aktualisiert die Dokumentation auf den bestaetigten Ist-Zustand nach dem Restart-Cut (Implementierung entfernt; Spezifikation bleibt Zielvertrag) und CHANGELOG unter [Unreleased]. Klaert bzw. markiert die bekannten Doku-Widersprueche: PROJECT.md (anonym/keine Benutzerkonten vs. SPECS Abschnitt 15); fine-concept-auth.md (heute); BACKEND_GRPC_URL/backend_grpc_url; fehlende gRPC-Tracepropagation vs. Zielvertrag; Netzanzahl drei vs. vier inkl. auth_net; abnahme.md Altports. Vertragsaenderungen nur als ausgewiesenes Spec-Delta. Keine toten Verweise auf geloeschte Artefakte. Testart: check-docs.sh --strict; check-relative-links.py; check-markdownlint.sh.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 README; PROJECT; architecture; quality; testing und CHANGELOG nennen den Restart-Cut und den Zielzustand korrekt
- [ ] #2 Doku-Widersprueche sind bereinigt oder als Spec-Delta bzw. offener Punkt dokumentiert
- [ ] #3 Keine Doku beschreibt geloeschte Artefakte als Ist-Zustand
- [ ] #4 check-docs; check-relative-links und markdownlint sind gruen
<!-- AC:END -->
