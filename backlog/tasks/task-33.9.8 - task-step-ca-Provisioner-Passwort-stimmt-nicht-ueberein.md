---
id: TASK-33.9.8
title: '[task] step-ca: Provisioner-Passwort stimmt nicht ueberein'
status: Done
assignee: []
created_date: '2026-12-14 19:58'
updated_date: '2026-12-14 20:04'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 91000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Auch mit frischen Volumes scheitert die Leaf-Ausstellung: Provisioner rechner-jwk wird angelegt, danach failed to decrypt JWE: invalid password. Vermutlich wird STEP_CA_PROVISIONER_PASSWORD bei Erzeugung und Nutzung unterschiedlich uebergeben (Escaping in local-secrets per printf %q, stdin vs Datei, unterschiedliche Variablen). Warden diagnostiziert im step-ca-Container und korrigiert stack-up.sh.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 20:04
---
STEP_CA_PASSWORD als einzige Quelle (Init, Ausstellung, Renewal); alte local-secrets-Eintraege werden mit Warnung ignoriert; JWE-Fehler mit klarer deutscher Meldung. Bats 20/20. Offen: docs/fine-concept-auth.md nennt noch zwei Passwoerter (Governance).
---
<!-- COMMENTS:END -->
