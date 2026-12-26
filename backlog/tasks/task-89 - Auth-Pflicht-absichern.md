---
id: TASK-89
title: Auth-Pflicht absichern
status: To Do
assignee: []
created_date: '2026-12-21 20:28'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 210000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Anonymer Zugriff auf Taschenrechner, History und OTLP-Gateway wird unterbunden (401). Robot-Framework-Tests sichern Login, Zugriffsschutz, Logout, erneuten Login als anderer User und getrennte History je User ab. Bezug: docs/SPECS.md Abschnitt 15.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Anonymer Zugriff auf den Taschenrechner liefert 401
- [ ] #2 Anonymer Zugriff auf die History liefert 401
- [ ] #3 Anonymer Zugriff auf das OTLP-Gateway liefert 401
- [ ] #4 Robot-Framework-Test a) Login ist erfolgreich
- [ ] #5 Robot-Framework-Test b) kein Zugriff ohne Anmeldung
- [ ] #6 Robot-Framework-Test c) Logout funktioniert
- [ ] #7 Robot-Framework-Test d) Login als anderer User nach Logout funktioniert
- [ ] #8 Robot-Framework-Test e) getrennte History je User ohne Vermischung
- [ ] #9 Robot-Framework-Tests laufen gruen in CI
<!-- AC:END -->
