# Planung eines Meilensteins

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/planung.md**

Diese Vorlage skizziert eine Zerlegung von Epic zu Story und Task. Verbindliche
Hierarchie und Ready-Kriterien stehen in [Task-Management](../task-management.md).
Regeln paralleler Lanes stehen in [project-start.md](../project-start.md).

## Ausgangslage

- **Meilenstein:** `{{meilenstein-kennung}}` — {{ziel}}
- **Exit-Kriterium:** {{messbares-ergebnis}}
- **Spezifikation:** {{pfad-und-abschnitt}}

## Zerlegung

| Ebene | Titel | Parent | Ergebnis |
| --- | --- | --- | --- |
| Epic | `[epic] {{epic-titel}}` | {{backlog-task-oder-keiner}} | {{epic-ergebnis}} |
| Story | `[story] {{story-titel}}` | `{{epic-task-id}}` | {{story-ergebnis}} |
| Task | `{{task-titel}}` | `{{story-task-id}}` | {{task-ergebnis}} |
| Subtask | `{{subtask-titel}}` | `{{task-id}}` | {{subtask-ergebnis}} |

## Eltern vor Kindern anlegen

`-p` verknüpft ein Kind mit dem Backlog-Task des Parents. Die unterstützten
Felder und Task-Typen stehen in
[Task-Management](../task-management.md#hierarchie-und-task-typen).

```bash
# Erst Epic und Story anlegen; IDs aus der CLI-Ausgabe übernehmen.
backlog task create "[epic] {{epic-titel}}" --type task \
  -a @{{rolle}} --ref docs/SPECS.md --ac "{{epic-kriterium}}"

backlog task create "[story] {{story-titel}}" --type task \
  -p <epic-id> -a @{{rolle}} --ac "{{story-kriterium}}"

backlog task create "{{task-titel}}" --type feature \
  -p <story-id> --dep <vorbedingung-id> -a @{{rolle}} \
  --ref docs/SPECS.md --doc {{dokumentationspfad}} \
  --ac "{{task-kriterium}}"
```

`--dep` nur für tatsächliche Vorbedingungen verwenden. Abhängigkeiten bilden
einen azyklischen Graphen. Tasks derselben Welle benötigen disjunkte
Schreibbereiche, damit sie parallel bearbeitet werden können.

## Planungspunkte

- [ ] Jede ausführbare Story ist in Tasks zerlegt.
- [ ] Jeder Task erfüllt die Definition of Ready und hat eine ausführende Rolle.
- [ ] Abhängigkeiten und Schreibbereiche sind erfasst.
- [ ] Abnahmekriterien und Nachweise sind benannt.
- [ ] Die Gate-Reihenfolge aus `project-start.md` ist eingeplant.
