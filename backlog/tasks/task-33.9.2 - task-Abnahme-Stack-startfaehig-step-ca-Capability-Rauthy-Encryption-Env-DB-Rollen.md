---
id: TASK-33.9.2
title: >-
  [task] Abnahme-Stack startfaehig: step-ca-Capability, Rauthy-Encryption-Env,
  DB-Rollen
status: Done
assignee: []
created_date: '2026-12-14 16:33'
updated_date: '2026-12-14 17:15'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 85000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Stack-Start scheitert: step-ca Exit 126 (braucht NET_BIND_SERVICE), rauthy Exit 139 (encryption.keys/encryption.key_active fehlen), migrate Exit 1 (DB-Rollen fehlen auf Bestandsvolume), otel-collector Exit 1 (Rauthy-Discovery). Warden behebt Compose/Init; Abnahme laeuft auf WEBUI_PORT=8444, weil 8443 vom Java-Stack belegt ist.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 17:15
---
Stack-Startfehler behoben: step-ca mit NET_BIND_SERVICE (dokumentiert), Rauthy-Encryption-/HQL-/RP-Env (idempotent erzeugt, TLS-Volume), DB-Rollen-Nachzug auf Bestandsvolume via stack-up, WEBUI_PORT/OIDC-Issuer gemeinsam uebersteuerbar. Fokussierte Bats 20/20; ein bekannter flakiger DB-Shutdown-Test. Abnahme auf Port 8444 folgt.
---
<!-- COMMENTS:END -->
