---
id: TASK-33.9.8
title: '[task] step-ca: Provisioner-Passwort stimmt nicht ueberein'
status: To Do
assignee: []
created_date: '2026-12-14 19:58'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 91000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Auch mit frischen Volumes scheitert die Leaf-Ausstellung: Provisioner rechner-jwk wird angelegt, danach failed to decrypt JWE: invalid password. Vermutlich wird STEP_CA_PROVISIONER_PASSWORD bei Erzeugung und Nutzung unterschiedlich uebergeben (Escaping in local-secrets per printf %q, stdin vs Datei, unterschiedliche Variablen). Warden diagnostiziert im step-ca-Container und korrigiert stack-up.sh.
<!-- SECTION:DESCRIPTION:END -->
