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

## Ausführungsagent

`fast-generic` führt als Agent der Rolle `backlog` die Befehle und Prüfläufe
aus, die der Orchestrator nicht selbst ausführen darf. Er hat `bash`, aber
keine Schreibrechte außerhalb des Backlogs; `edit` und `write` dienen dort
ausschließlich der Backlog-Pflege. `fast-generic` ist eine projektspezifische
Ergänzung und nicht in der Template-Agentenkonfiguration enthalten. Die
verbindliche Zuständigkeit und Schreibhoheit stehen in
[AGENTS.md](../AGENTS.md) und
[workflow.md](workflow.md#7-schreibhoheit-der-rollen).
Der Root-Agentenblock in `.opencode/oh-my-opencode-slim.json` enthält acht
Agenten; die Template-Konfiguration enthält sieben und kennt `fast-generic`
nicht.

## Konfiguration und Pflege

Die projektbezogenen Berechtigungen stehen in `opencode.jsonc`. Diese Datei ist
die Quelle für technische Berechtigungen; `AGENTS.md` bleibt die verbindliche
Projektregel. Die folgende Preset-Übersicht beschreibt die belegte
Projektkonfiguration, ohne Rollen oder Berechtigungen neu festzulegen.

### Presets

Die Presets sind in
`.opencode/oh-my-opencode-slim.json` konfiguriert. Es gibt sieben:
`OpenRouter-Free`, `OpenRouter-Nvidia`, `SubQSavantFree`, `free`, `openai`,
`opencode-go` und `opencode-test`. Aktiv ist `opencode-go`.

`SubQSavantFree` ist eine projektspezifische Erweiterung von `free`. Sie
überschreibt die Modelle für 16 Agenten, darunter `fast-generic`, mit
`opencode/subq-savant-1.4-free`: `oracle` nutzt die Variante `max`, die
übrigen Agenten `high`.

Neue Dokumente werden in [docs/index.md](index.md) eingetragen. Änderungen an
Rollen und Schreibbereichen richten sich nach [AGENTS.md](../AGENTS.md) und
dem dazugehörigen Workflow; diese Datei ist keine eigenständige Freigabe.
