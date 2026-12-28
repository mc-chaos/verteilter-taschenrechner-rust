# Vorlage für einen Meilenstein-Task

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/meilenstein.md**

Die Meilenstein-Tabelle und der zugehörige Backlog-Task werden gemeinsam
gepflegt. Verbindliche Regeln zu Kennungen und Abschluss stehen in
[project-start.md](../project-start.md#milestones); diese Vorlage fügt keine
zusätzlichen Planning-Gates hinzu.

## Felder

- **Kennung:** `{{M13-oder-M13.1}}`.
- **Titel:** `{{meilensteinziel}}`.
- **Status:** `geplant`, `aktiv`, `abgeschlossen` oder `abgebrochen`.
- **Zieltermin:** `{{JJJJ-MM-TT-oder-nicht-festgelegt}}`.
- **Task-ID:** `TASK-{{id}}`, nach Anlage in `docs/PROJECT.md` eintragen.

## Beschreibung

### Ziel

{{messbares-meilensteinergebnis}}

### Exit-Kriterien

- [ ] {{prüfbares-exit-kriterium-1}}
- [ ] {{prüfbares-exit-kriterium-2}}

### Abschlussnachweis

- **Gate-Nachweise:** {{Backlog-Kommentare-oder-verlinkte-Artefakte}}
- **Metriken:** {{ergebnis-und-messwerte}}
- **Retrospektive:** {{lernpunkte-und-folgemassnahmen}}

Ein Meilenstein ist laut [Projektstart](../project-start.md#milestones)
abgeschlossen, wenn die zugeordneten Tasks auf `Done` stehen, die
Gate-Nachweise verlinkt, Metriken erfasst und eine Retrospektive durchgeführt
sind.

## CLI-Beispiel

```bash
backlog task create "[Milestone] {{kennung}}: {{meilensteinziel}}" \
  --type task \
  -d "{{meilensteinziel-und-exit-kriterien}}" \
  --ac "{{exit-kriterium-1}}" \
  --ac "{{exit-kriterium-2}}"
```

Nach dem Anlegen die Task-ID und den bestätigten Status in
[PROJECT.md](../PROJECT.md#milestones) eintragen.
