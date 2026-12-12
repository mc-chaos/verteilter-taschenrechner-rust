---
id: TASK-18
title: 'WebUI: statische Oberflaeche und Nginx'
status: In Progress
assignee: []
created_date: '2026-12-12 14:31'
updated_date: '2026-12-12 17:03'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/SPECS.md
type: feature
ordinal: 18000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Die Oberflaeche ist horizontal zweigeteilt mit Eingabe und Ergebnis oben sowie den zehn neuesten Berechnungen unten
- [ ] #2 Alle spezifizierten Zustands- und Fehlertexte werden verwendet
- [ ] #3 Die clientseitige Validierung normalisiert Komma zu Punkt und sperrt Division durch Null
- [ ] #4 Barrierefreiheit: sichtbare Labels, aria-invalid, role=alert, aria-live und Fokusdarstellung
- [ ] #5 Nginx lauscht intern auf 8080 und ist der einzige Host-Port (Loopback)
- [ ] #6 Sicherheitsheader und Content-Security-Policy entsprechen der Spezifikation
- [ ] #7 API- und exakte OTLP-Pfade werden mit Rate-Limit weitergeleitet; andere otel-Pfade liefern 404
- [ ] #8 healthz antwortet mit 200 ok ohne Access-Log und Tracing
- [ ] #9 HTML ist no-store und traegt das dynamische Trace-Metaelement
<!-- AC:END -->
