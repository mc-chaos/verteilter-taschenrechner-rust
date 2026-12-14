---
id: TASK-33.9.6
title: '[task] CA-Verteilung: als Volume-Eigentuemer statt Root'
status: To Do
assignee: []
created_date: '2026-12-14 19:09'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 89000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
stack-up.sh bricht ab: install can't stat /home/step/certs/root_ca.crt (Permission denied). Der Exec läuft als Root, cap_drop ALL entfernt aber CAP_DAC_OVERRIDE; als uid 1000 (Eigentuemer) ist die Datei lesbar. Warden stellt alle CA-Verteilungs-Aufrufe auf uid 1000 um und validiert.
<!-- SECTION:DESCRIPTION:END -->
