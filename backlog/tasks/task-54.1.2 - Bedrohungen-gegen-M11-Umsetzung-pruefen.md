---
id: TASK-54.1.2
title: Bedrohungen gegen M11-Umsetzung pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:07'
labels: []
dependencies: []
references:
  - docs/threat-model.md
parent_task_id: TASK-54.1
type: task
ordinal: 161000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Jede Bedrohung ist umgesetzt oder akzeptiert oder offen markiert
- [x] #2 Jeder Beleg nennt Code-Pfad oder Konfiguration
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:07
---
Read-only-Pruefung aller 7 Bedrohungen aus threat-model.md gegen die M11-Umsetzung:
T-001 Token-Faelschung/Replay/Audience - umgesetzt (frontend auth.rs:444-469; backend auth.rs:360-392).
T-002 Session-Diebstahl/CSRF - umgesetzt (auth.rs:1017-1151; login_state-Cookie).
T-003 Rechteausweitung/Rollen - umgesetzt (is_admin auth.rs:334-336; owner=sub backend auth.rs:117-133; Nginx 403 fuer Admin-Pfade).
T-004 Secret-Leaks/Logs - akzeptiert mit Restgrenze (Nginx auth_no_query-Logformat; Secrets in config/local-secrets.conf).
T-005 XML/XXE - umgesetzt (calc-core soap.rs: DOCTYPE abgewiesen, 64 KiB Limit).
T-006 Container/Netz - umgesetzt (Compose-Haertung; Netzisolation).
T-007 OTLP-Missbrauch - umgesetzt (otel-collector-config.yaml OIDC; Rate-Limit; Debug-Exporter aus).
Nachpruefung des Orchestrators zu T-004: config/local-secrets.conf IST in .gitignore:30 erfasst (grep bestaetigt) - die Lane konnte es ohne git check-ignore nur nicht verifizieren. Restgrenze bleibt: lokale Datei im Klartext auf dem Host.
AC1 (jede Bedrohung umgesetzt/akzeptiert/offen) und AC2 (Beleg nennt Code-Pfad oder Konfiguration) erfuellt.
---
<!-- COMMENTS:END -->
