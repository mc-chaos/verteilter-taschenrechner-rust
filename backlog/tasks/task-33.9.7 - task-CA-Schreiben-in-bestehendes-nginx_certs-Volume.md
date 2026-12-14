---
id: TASK-33.9.7
title: '[task] CA-Schreiben in bestehendes nginx_certs-Volume'
status: To Do
assignee: []
created_date: '2026-12-14 19:23'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 90000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
stack-up.sh scheitert: /nginx-certs/ca.crt Permission denied. Das bestehende Volume gehoert uid 101 (webui), die CA-Verteilung schreibt als 1000 (step-ca). Warden schreibt Volume-Inhalte ueber podman unshare (Host-Namespace) bzw. einen root-Einmalcontainer ohne Volume-Loeschung; keine Capability-Erweiterung.
<!-- SECTION:DESCRIPTION:END -->
