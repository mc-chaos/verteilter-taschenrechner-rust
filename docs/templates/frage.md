# Vorlage für eine Frage an den Menschen

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/frage.md**

Jede Frage oder Entscheidung, die eine Antwort des Menschen braucht, wird
zusätzlich zur Nachricht als Backlog-Task erfasst. Siehe
[AGENTS.md](../../AGENTS.md#5-qualität-und-task-management).

## Inhalt

- **Titel:** `{{kurzer-entscheidbarer-fragetitel}}`.
- **Assignee:** `Mensch`.
- **CLI-Typ:** ein in [Task-Management](../task-management.md) akzeptierter Typ.
- **Frage und Kontext:** {{vollständige-frage-und-entscheidungskontext}}.
- **Benötigte Antwort bis:** {{datum-oder-offen}}.

Eine projektspezifische Frage-ID-Konvention ist nicht festgelegt. Erfinde keine
laufende Kennung, wenn der Task keine erhält.

## Abnahmekriterien

- {{frage-ist-dem-menschen-vorgelegt}}
- {{antwort-oder-ausstehender-status-ist-im-task-nachvollziehbar}}

## CLI-Beispiel

```bash
backlog task create "{{fragetitel}}" \
  --type task \
  -d "{{frage-und-kontext}}" \
  -a @Mensch \
  --ac "{{antwort-ist-im-task-dokumentiert}}"
```
