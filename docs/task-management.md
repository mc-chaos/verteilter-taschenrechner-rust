# Aufgabenverwaltung mit `backlog`

[README.md](../README.md) → [docs/index.md](index.md) →
**task-management.md**

Aufgaben werden über die `backlog`-CLI in `backlog/tasks/` geführt.
Rückverweis: [AGENTS.md](../AGENTS.md).

## Befehle

```bash
# Aufgaben anzeigen
backlog task list --plain

# Aufgabe ansehen oder ihren Status ändern
backlog task view <task-id>
backlog task edit <task-id> -s "In Progress"
backlog task edit <task-id> -s "Done"

# Aufgabe anlegen: Kriterien getrennt und einzeln prüfbar angeben
backlog task create "Dezimalvalidierung implementieren" \
  --type feature \
  --ref docs/SPECS.md \
  --doc docs/SPECS.md \
  --ac "Ungültige Operanden werden abgewiesen" \
  --ac "Der rote Test schlägt vor der Implementierung fehl"
```

Keine Kommas in `--ac`-Werten verwenden, da die CLI sie als Trenner behandelt.
Umsetzungsplan und Notizen gehören in den Task, nicht als neue Fachdetails in
die Spezifikation. Nur der Haupt-Agent spricht mit dem Menschen.

## Hierarchie und Task-Typen

Die Hierarchie lautet `Epic → Story → Task → Subtask`. Ein Child verweist mit
`--parent` auf genau den direkten Parent. Die fachliche Ebene steht im Titel;
sie wird nicht durch einen nicht unterstützten CLI-Typ ersetzt.

Von der CLI akzeptierte Task-Typen: `bug`, `feature`, `enhancement`, `task`,
`chore`, `docs`, `spike`. Fachliche Präfixe:

| Ebene | Titelpräfix | CLI-Typ |
|---|---|---|
| Milestone | `[Milestone]` | `task` |
| Epic | `[epic]` | `task` |
| Story | `[story]` | `task` |
| Entscheidung | `[decision]` | `task` |
| Task | ohne Präfix | einer der akzeptierten Typen |
| Subtask | ohne Präfix | einer der akzeptierten Typen |

## Definition of Ready

Ein ausführbarer Task hat:

1. Ein in einem Satz beschreibbares Ergebnis.
2. Einzelne, prüfbare Abnahmekriterien.
3. Genau eine ausführende Rolle und einen Schreibbereich.
4. Einen in einer Session abschließbaren Umfang.
5. Benannte und erfüllte oder markierte Abhängigkeiten.
6. Benannte Testart und Nachweis.
7. Keine offene Entscheidung, die nur der Mensch treffen kann.

Unpassende Tasks werden zerlegt. Nach drei erfolglosen Zerlegungsversuchen wird
der Task blockiert und analysiert.

## Die Ebenen und was eine Ebene nicht sein darf

- Milestone: Klar vorab definierte Ziele innerhalb des Projekts; es ist
  kein einzelner umsetzbarer Task, bündelt aber EPICs.
- Epic: Ein Epic bündelt ein größeres Ergebnis in Stories; es ist kein
  einzelner umsetzbarer Task.
- Story: Eine Story beschreibt ein nutzer- oder fachlich sichtbares
  Ergebnis innerhalb eines Epics; sie ist kein Implementierungs-Task.
- Task: Ein Task liefert ein eigenständig prüfbares Ergebnis für eine
  Story oder direkt für ein Epic; er ist keine Sammelstelle für mehrere
  unabhängige Ergebnisse.
- Subtask: Ein Subtask zerlegt einen Task in einen kleineren
  Arbeitsschritt; er ist kein eigenständiger Ersatz für das
  übergeordnete Ergebnis.

## Tasks, Entscheidungen und Dokumentation

Tasks referenzieren Spezifikation und Quellen mit `--ref`, zugehörige
Dokumentation mit `--doc`. ADRs und PDRs nennen die auslösende Task-ID. Die
Spezifikation nennt für spätere Änderungen den zugehörigen Task.

Milestones verwenden `M<Zahl>` oder `M<Zahl>.<Zahl>`, etwa `M1` und `M1.1`;
Statuswerte sind `geplant`, `aktiv`, `abgeschlossen`, `abgebrochen`.
Milestone-Tabelle und Task-Verweise stehen in [PROJECT.md](PROJECT.md).

## Bootstrap und Status

Einmalig dürfen Milestone und erste Tasks auf `main` angelegt werden, da ihre
IDs zuvor nicht existieren. Danach gehören alle Änderungen zu einem Task,
Branch und Worktree; Details in [workflow.md](workflow.md).

Der Task enthält Beschreibung, Abnahmekriterien, Plan, geänderte Dateien,
Gate-Voten als Kommentare und Status. Die jeweilige Lane verantwortet die
fachlichen Angaben zu ihrer Arbeit und legt ihr eigenes Votum ab. Der
Orchestrator darf den Backlog im eigenen Projekt mit `backlog` und
`scripts/backlog.sh` lesen und pflegen: Tasks anlegen und bearbeiten sowie
Status setzen. Er darf außerdem `git log` zur Historie verwenden. Die genauen
Host-Shell-Muster und ihre Grenzen stehen in
[workflow.md](workflow.md#7-schreibhoheit-der-rollen). Vor dem Start einer Lane
lässt der Orchestrator `fast-generic` den Index-Zustand mit `git status`
prüfen. Andere Befehle führt weiterhin `fast-generic` aus. Der Orchestrator
formuliert oder transkribiert keine Voten anderer Rollen.
