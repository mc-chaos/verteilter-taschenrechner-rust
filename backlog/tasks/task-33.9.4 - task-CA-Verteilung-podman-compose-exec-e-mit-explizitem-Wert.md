---
id: TASK-33.9.4
title: '[task] CA-Verteilung: podman-compose exec -e mit explizitem Wert'
status: To Do
assignee: []
created_date: '2026-12-14 18:43'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 87000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
stack-up.sh bricht bei der CA-Verteilung ab: podman-compose 1.6.0 interpoliert exec -e STEP_CA_PROVISIONER ohne Wert nicht (required variable ... missing a value); mit explizitem Wert funktioniert es. Warden korrigiert stack-up.sh (alle exec -e VAR-Aufrufe auf -e VAR=\"\" umstellen) und validiert.
<!-- SECTION:DESCRIPTION:END -->
