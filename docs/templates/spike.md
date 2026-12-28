# Vorlage für einen Spike

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/spike.md**

Ein Spike ist ein Task mit einem begrenzten Erkenntnisziel. Der CLI-Typ `spike`
ist in [Task-Management](../task-management.md) aufgeführt. Diese Vorlage
ändert nicht den normalen Branch-, Review- oder Merge-Ablauf.

## Frage und Umfang

- **Titel:** `{{erkenntnisziel}}`.
- **Ausgangsfrage:** {{konkrete-frage}}.
- **Zeitbox:** {{zeitraum-oder-aufwand}}.
- **Erwartetes Ergebnis:** {{entscheidung-oder-erkenntnis}}.
- **Assignee:** `{{rolle}}`.
- **Referenzen:** `--ref` auf die Spezifikation oder Quelle.

Die Zeitbox wird in der Beschreibung festgehalten; eine eigene CLI-Option dafür
ist in den Projektdokumenten nicht dokumentiert.

## Abnahmekriterien

- {{frage-ist-beantwortet-oder-grenze-der-erkenntnis-ist-benannt}}
- {{ergebnis-und-belege-sind-im-task-dokumentiert}}
- {{notwendige-folgearbeit-ist-benannt}}

## CLI-Beispiel

```bash
backlog task create "{{erkenntnisziel}}" \
  --type spike \
  -d "{{ausgangsfrage-zeitbox-und-erkenntnisziel}}" \
  -a @{{rolle}} \
  --ref {{spezifikation-oder-quelle}} \
  --ac "{{ergebnis-und-beleg-sind-dokumentiert}}"
```
