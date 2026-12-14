---
id: TASK-33.9.9
title: '[task] Rauthy ENC_KEYS/ENC_KEY_ACTIVE im korrekten Format'
status: To Do
assignee: []
created_date: '2026-12-14 20:07'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 92000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rauthy 0.38.3 panicked beim Start: Invalid ENC_KEYS / ENC_KEY_ACTIVE. Das von stack-up.sh erzeugte Format ist falsch. Erwartet wird laut Rauthy-Doku id/base64(32 Byte AES-Key), kommasepariert, ENC_KEY_ACTIVE=id. Warden korrigiert die Generierung und belegt den Fix, indem der rauthy-Container tatsaechlich startet und der Health-Endpunkt antwortet.
<!-- SECTION:DESCRIPTION:END -->
