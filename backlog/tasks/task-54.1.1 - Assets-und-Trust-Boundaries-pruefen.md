---
id: TASK-54.1.1
title: Assets und Trust Boundaries pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:04'
labels: []
dependencies: []
references:
  - docs/threat-model.md
parent_task_id: TASK-54.1
type: task
ordinal: 160000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Assets und Boundaries sind gegen die vier Netze und die Auth-Kette abgeglichen
- [x] #2 Jede Boundary hat eine Gegenmassnahme oder ein offenes Risiko
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:04
---
Read-only-Analyse der Trust Boundaries und Assets gegen die vier Netze und die Auth-Kette (threat-model.md, podman-compose.yml, architecture.md, security.md, security-architecture.md, fine-concept-auth.md).
Boundaries geprueft: Host/Browser -> Nginx; Nginx -> Frontend (BFF); Frontend -> Backend (SOAP); Backend -> DB/Redis; Frontend/Backend -> OTLP-Collector; Komponenten -> Rauthy/step-ca; Host -> internes Netz. Jede Boundary hat Gegenmassnahmen; offene Risiken unten.
Befunde:
F-01 hoch - db ohne cap_drop/read_only/tmpfs (dokumentierte Ausnahme, security.md:116-120).
F-02 hoch - interne Strecken bleiben Klartext-HTTP (security-architecture.md:105, threat-model.md:103).
F-03 mittel - kein Rate-Limit fuer Rauthy otp_resend (threat-model.md:148-150).
F-04 mittel - Sessions nur im Speicher des Frontends, nicht verteilt (threat-model.md:85-87).
F-05 mittel - step-ca-Leafs laufen nach ca. 24 h ab, wenn Renewal fehlschlaegt (threat-model.md:159-161).
F-06 niedrig - Audiences nicht vollstaendig benannt (fine-concept-auth.md:548-550).
F-07 niedrig - Rauthy 0.38.3 gepinnt, aber 0.x (threat-model.md:147).
F-08 niedrig - OIDC-Auth-Extension Version fuer Collector 0.114.0 nicht geprueft (fine-concept-auth.md:686-689).
F-09 niedrig - admin-Sub aendert sich bei neuem Rauthy-Volume (threat-model.md:151-152).
F-10 niedrig - Nginx prueft OTLP-Token nicht selbst, reicht Authorization nur durch (nginx.conf:272, 292, 312).
F-11 niedrig - keine Redis-ACL je Dienst (security.md:115-121).
F-12 info - owner=sub wird serverseitig erzwungen.
F-13 info - die vier Netze sind klar getrennt.
F-14 info - einziger Host-Port ist WebUI auf Loopback.
F-15 info - Token-Validierung je Komponente (iss, exp, aud, typ at+jwt).
AC1 (Abgleich mit Netzen und Auth-Kette) und AC2 (Gegenmassnahme oder offenes Risiko je Boundary) erfuellt.
---
<!-- COMMENTS:END -->
