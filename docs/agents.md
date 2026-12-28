# Agenten und Rollen

[README.md](../README.md) → [docs/index.md](index.md) →
**agents.md**

Diese Übersicht fasst die im Projekt belegten Rollen und Agenten zusammen.
Verbindliche Regeln und Schreibbereiche stehen in [AGENTS.md](../AGENTS.md);
die ausführliche Schreibhoheit ist in
[workflow.md](workflow.md#7-schreibhoheit-der-rollen) beschrieben.

## Rollen

| Rolle | Zuständigkeit | Agenten |
| --- | --- | --- |
| `orchestrator` | Verteilt und verfolgt Aufgaben, verwaltet den Backlog und integriert nach den Gates. | `orchestrator` |
| `governance` | Pflegt Projekt- und Prozessdokumentation. | `chronicler`, `documenter` |
| `smith` | Implementiert Produktcode und Projektmanifeste. | `smith` |
| `prover` | Schreibt Tests unabhängig von der Implementierung. | `prover` |
| `warden` | Pflegt Betriebsfläche, Werkzeuge, Hooks und CI-Konfiguration. | `warden` |
| `backlog` | Führt zugewiesene Backlog-, Git- und Prüfaufträge aus. | `fast-generic` |

Die genauen Pfade pro Rolle stehen ausschließlich in
[workflow.md](workflow.md#7-schreibhoheit-der-rollen). Rollen werden nicht
durch diese Übersicht neu definiert.

## Prüf- und Dokumentationsagenten

| Agent oder Skill | Einsatz |
| --- | --- |
| `validator` | Führt Test- und Qualitätsprüfungen aus und dokumentiert Befehle, Exit-Codes und Ergebnisse. |
| Skill `judge` | Prüft Abnahmekriterien und Nachweise, nicht die Codequalität. |
| `skeptic` | Prüft Vorschläge vor der Umsetzung, falls im Host verfügbar. |
| `paladin` | Übernimmt die Gegenposition nach der Umsetzung und führt das Review aus. |
| `chronicler` | Aktualisiert nach bestandenem Review Changelog, README und betroffene Projektdokumentation. |

Die Reihenfolge und Abgrenzung der Gates stehen in
[project-start.md](project-start.md#gate-kette). Voten werden von der
Prüfrolle im Backlog-Task abgelegt; der Orchestrator formuliert oder
transkribiert sie nicht.

## Konfiguration und Pflege

Die projektbezogenen Berechtigungen stehen in `opencode.jsonc`. Diese Datei ist
die Quelle für technische Berechtigungen; `AGENTS.md` bleibt die verbindliche
Projektregel. Skill- und Preset-Zuordnungen werden hier nicht dupliziert.

Neue Dokumente werden in [docs/index.md](index.md) eingetragen. Änderungen an
Rollen und Schreibbereichen richten sich nach [AGENTS.md](../AGENTS.md) und
dem dazugehörigen Workflow; diese Datei ist keine eigenständige Freigabe.
