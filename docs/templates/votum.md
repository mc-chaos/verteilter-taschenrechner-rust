# Votum: {{gate}}

Diese Vorlage ist für den Kommentar im zugehörigen Backlog-Task gedacht. Das
Projekt führt kein separates Votum-Verzeichnis. Die Gate-Reihenfolge und
Zuständigkeiten stehen in [project-start.md](../project-start.md#gate-kette).

## Kopf

- **Task-ID:** `TASK-{{id}}`
- **Prüfrolle:** `{{agent-oder-skill}}`
- **Datum:** {{JJJJ-MM-TT}}
- **Ergebnis:** `{{pass|fail|fail-mit-Auflagen}}`

## Abnahmekriterien und Nachweise

| Kriterium | Erfüllt | Beleg |
| --- | --- | --- |
| {{kriterium-1}} | {{ja/nein}} | {{datei-zeile-oder-kommando-und-ausgabe}} |
| {{kriterium-2}} | {{ja/nein}} | {{datei-zeile-oder-kommando-und-ausgabe}} |

## Befunde und Auflagen

- **{{befund-oder-auflage}}:** {{konkrete-beschreibung}}.
  **Beleg:** {{datei-zeile-kommando-oder-artefakt}}.

## Empfehlung

`{{merge|nicht mergen|nach Auflagen mergen}}` — {{kurze-begründung}}.

## Hinweise

- Ein Befund nennt den konkreten Mangel und einen überprüfbaren Beleg.
- Nicht geprüfte Kriterien oder nicht verfügbare Nachweise ausdrücklich nennen.
- Prüfvoten werden von der Prüfrolle im Task-Kommentar abgelegt; der
  Orchestrator schreibt oder transkribiert sie nicht.
- Für das Review gelten das Verdict-Schema und die Prüfmethode in
  [review.md](review.md).
