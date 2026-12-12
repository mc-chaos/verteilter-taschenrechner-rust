---
id: TASK-18
title: 'WebUI: statische Oberflaeche und Nginx'
status: Done
assignee: []
created_date: '2026-12-12 14:31'
updated_date: '2026-12-12 18:21'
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
- [x] #1 Die Oberflaeche ist horizontal zweigeteilt mit Eingabe und Ergebnis oben sowie den zehn neuesten Berechnungen unten
- [x] #2 Alle spezifizierten Zustands- und Fehlertexte werden verwendet
- [x] #3 Die clientseitige Validierung normalisiert Komma zu Punkt und sperrt Division durch Null
- [x] #4 Barrierefreiheit: sichtbare Labels, aria-invalid, role=alert, aria-live und Fokusdarstellung
- [x] #5 Nginx lauscht intern auf 8080 und ist der einzige Host-Port (Loopback)
- [x] #6 Sicherheitsheader und Content-Security-Policy entsprechen der Spezifikation
- [x] #7 API- und exakte OTLP-Pfade werden mit Rate-Limit weitergeleitet; andere otel-Pfade liefern 404
- [x] #8 healthz antwortet mit 200 ok ohne Access-Log und Tracing
- [x] #9 HTML ist no-store und traegt das dynamische Trace-Metaelement
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-12 18:20
---
Test-Gate PASS auf 82484ec: bats tests/unit Exit 0 (15/15 ok), fmt Exit 0, clippy Exit 0, test --workspace Exit 0 (3 passed), test --manifest-path tests/Cargo.toml Exit 0 (101 passed). Arbeitsbaum vor/nach sauber, HEAD unverändert. [CLI-Aufruf durch fast-generic]
---

author: validator
created: 2026-12-12 18:21
---
Test-Gate PASS auf 82484ec: bats tests/unit Exit 0 (15/15 ok), fmt Exit 0, clippy Exit 0, test --workspace Exit 0 (3 passed), test --manifest-path tests/Cargo.toml Exit 0 (101 passed). Arbeitsbaum vor/nach sauber, HEAD unverändert. [CLI-Aufruf durch fast-generic]
---

author: judge
created: 2026-12-12 18:21
---
Judge-Gate pass: alle 9 Abnahmekriterien einzeln gegen Code und Nachweise belegt (Revision 82484ec). [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 18:21
---
Devil-Gate pass: keine belegbare Spezifikationsverletzung. Härtungshinweise (limit_req_status 429 für OTLP-Zonen, maxlength im Formular) sind nicht blockierend. [CLI-Aufruf durch fast-generic]
---

author: paladin
created: 2026-12-12 18:21
---
Review-Gate pass auf 82484ec: keine Secrets, kein innerHTML/eval, Fremdwerte über textContent, CSP/Sicherheitsheader vollständig, server_tokens off, Rate-Limits, POST-only-OTLP 256k, /healthz ohne Proxy, Container non-root UID 101. Nicht blockierend: Image-Tag statt Digest. [CLI-Aufruf durch fast-generic]
---

author: chronicler
created: 2026-12-12 18:21
---
Doku-Gate: CHANGELOG.md und README.md (Nutzung) auf den Ist-Zustand der WebUI gebracht; übrige docs geprüft und zutreffend. [CLI-Aufruf durch fast-generic]
---
<!-- COMMENTS:END -->
