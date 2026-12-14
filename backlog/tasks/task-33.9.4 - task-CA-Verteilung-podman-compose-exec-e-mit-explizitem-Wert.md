---
id: TASK-33.9.4
title: '[task] CA-Verteilung: podman-compose exec -e mit explizitem Wert'
status: Done
assignee: []
created_date: '2026-12-14 18:43'
updated_date: '2026-12-14 18:55'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 87000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
stack-up.sh bricht bei der CA-Verteilung ab: podman-compose 1.6.0 interpoliert exec -e STEP_CA_PROVISIONER ohne Wert nicht (required variable ... missing a value); mit explizitem Wert funktioniert es. Warden korrigiert stack-up.sh (alle exec -e VAR-Aufrufe auf -e VAR=\"\" umstellen) und validiert.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 18:55
---
exec -e-Optionen: STEP_CA_PROVISIONER/RAUTHY_INTERNAL_URL mit explizitem Wert; STEP_CA_PROVISIONER_PASSWORD per stdin (nicht in der Prozessliste); bewusst wertlose Optionen kommentiert. Trockenlauf belegt Interpolation ok.
---
<!-- COMMENTS:END -->
