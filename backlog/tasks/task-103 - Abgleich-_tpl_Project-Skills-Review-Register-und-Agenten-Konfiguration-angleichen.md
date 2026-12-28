---
id: TASK-103
title: >-
  Abgleich _tpl_Project: Skills, Review-Register und Agenten-Konfiguration
  angleichen
status: To Do
assignee: []
created_date: '2026-12-28T12:22:47Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 221000
workflow_history:
  - at: '2026-12-28T12:22:48Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In .agents/skills fehlen 28 der 74 Template-Skills: agent-bus, architecture-blueprint-generator, audit-integrity, bash-linux, bash-scripting, breakdown-epic-pm, breakdown-feature-prd, breakdown-test, ci-cd-security, codeql, create-architectural-decision-record, create-implementation-plan, dependabot, editorconfig, fedora-linux-triage, github-actions-hardening, grilling, multi-stage-dockerfile, prd, repo-standardizer, secret-scanning, security-review, structured-autonomy-generate, structured-autonomy-implement, structured-autonomy-plan, test-gap-audit, threat-model-analyst, verification-planning. skills-lock.json hat 27992 Bytes (Template 27799). docs/skills-review.md und scripts/skills-review-check.sh fehlen (Review-Register). Native Agenten: 8 (Template 7) mit zusaetzlichem fast-generic; Top-Level-Slim-Agents ebenfalls 8; Preset SubQSavantFree zusaetzlich. .opencode/plugins/bus-watcher vorhanden.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Fehlende Template-Skills geprueft und uebernommen oder projektspezifisch begruendet ausgelassen
- [ ] #2 skills-lock.json aktualisiert; Hash-Werte stimmen
- [ ] #3 docs/skills-review.md als Review-Register angelegt und mit scripts/skills-review-check.sh geprueft
- [ ] #4 Abweichungen bei Agenten (fast-generic) und Presets in docs/agents.md dokumentiert oder angeglichen
<!-- AC:END -->
