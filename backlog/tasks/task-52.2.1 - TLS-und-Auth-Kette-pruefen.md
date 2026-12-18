---
id: TASK-52.2.1
title: TLS- und Auth-Kette pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 20:53'
labels: []
dependencies: []
references:
  - docs/adr-0002-auth-idp-tls.md
parent_task_id: TASK-52.2
type: task
ordinal: 152000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Jeder Uebergang Browser bis Backend hat eine belegte Tokenpruefung
- [x] #2 Oeffentliche Ausnahmen sind gegen SPECS.md Abschnitt 15 abgeglichen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 20:53
---
Read-only-Analyse der TLS-/Auth-Kette (Browser -> Nginx -> Frontend -> SOAP -> Backend -> IdP; OTLP -> Collector).
Kette belegt: Nginx terminiert TLS und prueft kein Token (nginx.conf:48-52, 133-160); die Session prueft das Frontend (auth.rs:397-442, 445-469: iss, exp, aud, typ at+jwt, id_token abgelehnt); Token-Exchange fuer das Backend per RFC 8693 (auth.rs:805-817); Backend prueft selbst inklusive JWKS und setzt owner=sub (auth.rs:360-392, 127-133); OTLP-Receiver pruechen per OIDC (otel-collector-config.yaml:24-29, 123-131); DB/Redis nutzen native Auth statt OIDC.
Oeffentliche Ausnahmen (/healthz, /api/health, Login-/Callback-/Logout-Pfade, statische Assets, OTLP ohne gueltiges Token) sind in SPECS.md Abschnitt 15 FR-01/FR-04/FR-05 gedeckt.
Befunde:
F1 mittel - Validierung je Komponente statt zentral (so spezifiziert).
F2 niedrig - Ausnahmen vollstaendig dokumentiert.
F3 mittel - OIDC-Authentifikator haengt von OIDC_ISSUER und OIDC_AUDIENCE_COLLECTOR aus der Umgebung ab; der Deploy-Check muss deren Gesetztsein pruefen.
F4 niedrig - Nginx prueft keine Tokens auf den /auth-Pfaden (Session liegt im Frontend).
F5 (von der Lane als hoch gelistet, inhaltlich positiv) - owner=sub wird serverseitig erzwungen, das ist das zentrale Sicherheitsmerkmal.
F6 niedrig - DB/Redis ohne OIDC (native Auth und Netzsegmentierung).
Nicht geprueft: step-ca-Rotation, JWKS-Neuladung bei unbekanntem kid, Authorization-Header-Durchleitung durch Nginx (brauchen Laufzeit-/Integrationstest).
AC1 (Uebergaenge belegt) und AC2 (Ausnahmen gedeckt) erfuellt.
---
<!-- COMMENTS:END -->
