# Meilenstein-Übersicht

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/meilensteine.md**

Die verbindliche Übersicht der Projekt-Meilensteine ist die Tabelle in
[PROJECT.md](../PROJECT.md#milestones). Diese Vorlage ersetzt sie nicht und
führt keine zusätzliche Standardfolge von Meilensteinen ein.

## Pflege der Übersicht

Für jeden vorhandenen Meilenstein zeigt die Tabelle in `PROJECT.md` Kennung,
Ziel, Zieltermin, Status und zugehörige Backlog-Task-ID. Die zulässigen
Kennungs- und Statusformen stehen in
[project-start.md](../project-start.md#milestones).

| Kennung | Ziel | Zieltermin | Status | Backlog-Task-ID |
| --- | --- | --- | --- | --- |
| `M{{zahl}}` | {{projektziel}} | {{datum-oder-nicht-festgelegt}} | `{{status}}` | `TASK-{{id}}` |

Die Statuswerte der Meilenstein-Tabelle sind nicht mit den Task-Statuswerten
aus `backlog/config.yml` gleichzusetzen. Die aktuelle Backlog-Konfiguration
steht in [backlog-config.yml](backlog-config.yml).

## Zerlegung

Die Task-Hierarchie lautet Epic → Story → Task → Subtask. Zulässige CLI-Typen,
Titelpräfixe und Definition of Ready stehen in
[Task-Management](../task-management.md#hierarchie-und-task-typen).

Eine konkrete Zerlegung mit Eltern-vor-Kind-Kommandos zeigt
[planung.md](planung.md). Für ein einzelnes Meilenstein-Ziel siehe
[meilenstein.md](meilenstein.md).
