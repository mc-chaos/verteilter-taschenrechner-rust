---
id: TASK-33.9.10
title: >-
  [task] Rauthy-Bootstrap-Key erreicht IdP und Bootstrap-Skript erreichbar
  machen
status: Done
assignee: []
created_date: '2026-12-14 20:24'
updated_date: '2026-12-14 22:04'
labels: []
dependencies: []
parent_task_id: TASK-33.9
ordinal: 94000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der von stack-up.sh erzeugte Bootstrap-API-Key wird im rauthy-Service (podman-compose.yml, Zeilen 475-518) nicht als Env gesetzt, daher antwortet die Admin-API mit 401. Zudem spricht scripts/rauthy-bootstrap.sh https://rauthy:8443 vom Host an, was nur im Podman-Netz aufloesbar ist (stack-up.sh loest das ueber podman-compose run frontend). Warden korrigiert Env-Namen (Rauthy-Doku/Source pruefen), Durchreichung und Ausfuehrungsweg und belegt: Bootstrap laeuft, Admin-Sub ermittelbar, Stack gesund auf 8444.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-14 22:04
---
Bootstrap-Key als BOOTSTRAP_API_KEY/_SECRET an Rauthy durchgereicht; rauthy-bootstrap.sh laeuft via podman-compose im Netz; Admin-Sub ermittelt und app.admin_sub gesetzt; issuer-proxy loest den internen Issuer; nginx_certs-Ownership (uid 101) und migrate-Abhaengigkeit korrigiert; db_migrations-Wartebedingung gegen Init-Race gehaertet. Nachweis: stack-up Exit 0, healthz 200, Rauthy-Health 200, migrate 0, Collector ohne Issuer-Fehler, Bootstrap admin/user1/user2 + 4 Clients, bats 131/131.
---
<!-- COMMENTS:END -->
