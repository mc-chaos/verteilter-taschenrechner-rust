---
id: TASK-110.12
title: 'Restart-Cut: App-Infrastruktur entfernen und Pipeline anpassen (Warden)'
status: To Do
assignee: []
created_date: '2026-12-29T01:22:53Z'
labels: []
milestone: m-1
dependencies:
  - TASK-109
references:
  - docs/SPECS.md
  - docs/quality.md
documentation:
  - docs/quality.md
parent_task_id: TASK-110
priority: high
type: chore
ordinal: 240000
workflow_history:
  - at: '2026-12-29T01:22:53Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rolle: warden. Schreibbereich: podman-compose.yml; config/env-template; services/db/; services/otel/; App-Skripte in scripts/; .github/; .gitignore; .containerignore; .dockerignore; scripts/doctor.sh. Entfernt App-Infrastruktur und App-Skripte (stack-up.sh; stack-down.sh; run-e2e.sh; run-robot.sh; rauthy-bootstrap.sh; reload-otel-collector.sh; toggle-otel-debug.sh; leaf-renewal-metrics.sh) sowie config/env-template; config/local-secrets.conf bleibt lokal und unversioniert unangetastet. Passt doctor.sh an (kein Zwang zu geloeschter env-template); entfernt services/otel/runtime-Ausnahmen aus Ignore-Dateien; deaktiviert/anpasst CI-Jobs robot-auth und Release-Binary-Erwartungen bis zum Neubau ohne Gate-Abschwaechung; prueft dependabot/osv-Pfade. Pipeline-Skripte (cargo.sh; doctor.sh; backlog.sh; check-docs.sh; check-markdownlint.sh; check-relative-links.py; clean-tmp.sh; normalize-markdown.sh; skills-review-check.sh) bleiben erhalten. Teil der koordinierten S1-Cut-Welle mit gemeinsamer Gate-Kette. Testart: shellcheck; yamllint; bats tests/unit; doctor.sh; CI-Lint.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 App-Komponenten (Compose; services/db; services/otel; App-Skripte; config/env-template) sind entfernt
- [ ] #2 doctor.sh fordert keine geloeschte env-template mehr und bleibt gruen
- [ ] #3 Pipeline-Skripte und Governance-Bats bleiben erhalten
- [ ] #4 shellcheck; yamllint; bats tests/unit; doctor.sh und CI-Lint sind gruen
<!-- AC:END -->
