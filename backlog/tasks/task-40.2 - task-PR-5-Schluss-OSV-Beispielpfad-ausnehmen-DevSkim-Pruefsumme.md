---
id: TASK-40.2
title: '[task] PR #5 Schluss: OSV-Beispielpfad ausnehmen, DevSkim-Pruefsumme'
status: Done
assignee: []
created_date: '2026-12-15 10:00'
updated_date: '2026-12-15 10:13'
labels: []
dependencies: []
parent_task_id: TASK-40
ordinal: 106000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Verbleibende rote Checks auf PR #5: (a) OSV meldet certifi und idna aus .agents/skills/rf-setup/assets/examples/requirements.txt - das Beispiel-Asset ist keine ausgelieferte Abhaengigkeit; Pfad vom OSV-Scan ausnehmen (--exclude, dokumentiert) statt weitere Python-Pins zu pflegen; (b) DevSkim DS173237 auf OSV_SCANNER_SHA256 in .github/workflows/osv-scanner.yml - Pruefsumme ist kein Geheimnis; Inline-Suppression mit Begruendung. Danach PR #5 erneut pruefen und bei Gruen mergen.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-15 10:13
---
OSV-Beispielpfad ausgenommen, DevSkim-Pruefsumme inline als FP markiert. Volle Kette gruen.
---
<!-- COMMENTS:END -->
