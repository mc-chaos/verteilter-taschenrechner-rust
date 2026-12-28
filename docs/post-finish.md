# Meilenstein-Abschluss

[README.md](../README.md) → [docs/index.md](index.md) →
**post-finish.md**

Diese Seite fasst den belegten Projektabschluss eines Meilensteins zusammen.
Sie führt keinen zusätzlichen automatischen Audit-Lauf, kein Preset und keine
neue Task-Struktur ein. Die verbindlichen Regeln stehen in
[project-start.md](project-start.md#milestones),
[AGENTS.md](../AGENTS.md) und [workflow.md](workflow.md).

## Abschlusskriterien

Ein Meilenstein gilt als abgeschlossen, wenn:

- alle zugeordneten Tasks abgeschlossen sind;
- Gate-Nachweise im Backlog verlinkt sind;
- die Meilenstein-Metriken erfasst sind;
- eine Retrospektive durchgeführt wurde.

Die Kennung, das Ziel und der Status des Meilensteins werden in der Tabelle
unter [PROJECT.md](PROJECT.md#milestones) geführt. Die Zuordnung zum
Backlog-Task und die geltenden Statuswerte stehen dort ebenfalls.

## Arbeiten nach dem Abschluss

- Nach einem abgeschlossenen Epic oder Meilenstein führt der Orchestrator die
  in [AGENTS.md](../AGENTS.md) beschriebene Kontextverdichtung aus, bevor er
  die nächste Einheit verteilt.
- Nach erfolgreichem Merge werden Branch und Worktree gemäß
  [workflow.md](workflow.md) aufgeräumt.

## Abgrenzung

Eine allgemeine Definition of Done steht in
[AGENTS.md](../AGENTS.md#6-definition-of-done). Die Gate-Reihenfolge und die
Ablage von Nachweisen beschreibt
[project-start.md](project-start.md#gate-kette). Diese Dokumente werden hier
nicht dupliziert.
