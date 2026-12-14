---
id: TASK-33.9.5
title: '[task] CA-Root-Verteilung: Rechte-Fehler und fehlende Init-Werte'
status: To Do
assignee: []
created_date: '2026-12-14 18:58'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 88000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
stack-up.sh bricht ab: install can't change permissions of /step-ca-root (Volume gehört step uid 1000, exec läuft als Root ohne CAP_FOWNER wegen cap_drop ALL). Zudem fehlen RAUTHY_BOOTSTRAP_API_KEY, RAUTHY_ADMIN_EMAIL, RAUTHY_USER1_EMAIL, RAUTHY_USER2_EMAIL, ADMIN_SUB in local-secrets. Warden korrigiert stack-up.sh (Kopie ohne chmod bzw. als Eigentümer) und die idempotente Init-Erzeugung; Admin-Sub wird zur Laufzeit nach dem Bootstrap ermittelt.
<!-- SECTION:DESCRIPTION:END -->
