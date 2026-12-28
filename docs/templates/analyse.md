# Vorlage für einen Analyse-Task

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/analyse.md**

Ein Analyse-Task klärt eine konkrete offene Frage und hält Ergebnis sowie
Folgebedarf im Backlog fest. Er ist keine eigene CLI-Task-Art; verwende einen
passenden Typ aus [Task-Management](../task-management.md).

## Inhalt

- **Titel:** `{{analyseziel}}`.
- **Auslöser:** {{ursache-oder-neu-erkanntes-arbeitspaket}}.
- **Analysefrage:** {{konkrete-frage-die-beantwortet-werden-soll}}.
- **Assignee:** `{{rolle}}`.
- **Referenzen:** `--ref` auf die Spezifikation und weitere relevante Quellen.

## Ergebnis und Abnahmekriterien

### Frage und Kontext

{{fragestellung-rahmenbedingungen-und-betroffener-bereich}}

### Abnahmekriterien

- {{ergebnis-und-belege-sind-im-task-dokumentiert}}
- {{folgearbeit-oder-kein-weiterer-handlungsbedarf-ist-benannt}}
- {{bei-bedarf-sind-folgetasks-abgeleitet}}

Nicht jede Analyse muss Folge-Tasks erzeugen. Die Hierarchie und Definition of
Ready stehen in [Task-Management](../task-management.md).

## CLI-Beispiel

```bash
backlog task create "{{analyseziel}}" \
  --type task \
  -d "{{auslöser-und-analysefrage}}" \
  -a @{{rolle}} \
  --ref {{spezifikation-oder-quelle}} \
  --ac "{{analyseergebnis-ist-dokumentiert}}" \
  --ac "{{folgearbeit-oder-kein-bedarf-ist-benannt}}"
```
