---
id: TASK-52.1.2
title: Container-Haertung pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-18 07:38'
labels: []
dependencies: []
references:
  - podman-compose.yml
parent_task_id: TASK-52.1
type: task
ordinal: 151000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Je Dienst non-root und read_only und cap_drop und no-new-privileges und tmpfs erfasst
- [x] #2 Jede Abweichung zur Haertungsliste in SPECS.md Abschnitt 6 ist begruendet
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 20:49
---
Read-only-Analyse der Container-Haertung gegen SPECS.md Abschnitt 6 und security.md.
Je Dienst erfasst: webui, frontend, mq, oteltui, migrate, issuer-proxy, rauthy = non-root + read_only + cap_drop ALL + no-new-privileges + tmpfs /tmp. db und otel-collector weichen ab. step-ca laeuft als root (dokumentiert, NET_BIND_SERVICE).
Begruendet akzeptiert: BF-03 db ohne cap_drop (PostgreSQL-Image braucht CHOWN/SETUID/SETGID), BF-05 step-ca als root (Port 9000).
Nicht dokumentierte Abweichungen:
BF-01 - db ohne read_only (podman-compose.yml).
BF-02 - db ohne tmpfs /tmp.
BF-04 - otel-collector ohne tmpfs /tmp.
Alle Image-Tags sind gepinnt; Bind-Mounts mit :Z ohne Ueberschneidung.
AC1 erfuellt; AC2 NICHT erfuellt (BF-01, BF-02, BF-04 sind nicht begruendet).
---

author: warden
created: 2026-12-18 07:38
---
Container-Haertung abgeschlossen: otel-collector hat jetzt tmpfs /tmp (podman-compose.yml). Die db-Ausnahmen (kein read_only/tmpfs/cap_drop) bleiben bewusst bestehen, weil der PostgreSQL-Einstiegspunkt Root-Rechte braucht, und sind in docs/security.md dokumentiert (TASK-52.3.2). Alle uebrigen Dienste erfuellen non-root, read_only, cap_drop, no-new-privileges und tmpfs.
---
<!-- COMMENTS:END -->
