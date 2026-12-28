# Vorlage für einen Task

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/task.md**

Ein Task liefert ein eigenständig prüfbares Ergebnis für eine Story oder ein
Epic. Verbindliche Hierarchie, Typen und Definition of Ready stehen in
[Task-Management](../task-management.md).

## Felder

- **Titel:** `{{task-titel}}`, ohne Ebenenpräfix.
- **CLI-Typ:** `bug`, `feature`, `enhancement`, `task`, `chore`, `docs` oder
  `spike`.
- **Parent:** `{{story-oder-epic-task-id}}`, falls der Task ein Kind ist; CLI:
  `-p`.
- **Assignee:** genau eine ausführende Rolle.
- **Abhängigkeiten:** je Vorbedingung eine `--dep`-Angabe.
- **Quellen:** `--ref` für Spezifikation und relevante Quellen;
  `--doc` für zugehörige Dokumentation.
- **Abnahmekriterien:** einzeln prüfbare `--ac`-Werte ohne Kommas.
- **Plan:** Vorgehen und Risiken bei Arbeitsbeginn im Task festhalten.

Für jeden Task gehören Feature-Branch und Worktree dazu; Worktrees liegen unter
`worktrees/`. Das verbindliche Branch-Muster steht in
[workflow.md](../workflow.md).

Subtasks verwenden dieselbe Vorlage ohne Ebenenpräfix. Tasks derselben Welle
können parallel laufen, wenn die Schreibbereiche disjunkt sind. Abhängigkeiten
müssen azyklisch sein; Details stehen in
[project-start.md](../project-start.md).

## Beschreibung

### Ergebnis und Kontext

{{eigenständig-prüfbares-ergebnis-und-kontext}}

### Schreibbereich

{{betroffene-pfade}}

### Definition of Ready

- Ergebnis ist in einem Satz beschreibbar.
- Abnahmekriterien sind einzeln prüfbar.
- Eine Rolle und ein Schreibbereich sind benannt.
- Umfang, Abhängigkeiten, Testart und Nachweis sind klar.
- Es gibt keine offene Frage, die nur der Mensch beantworten kann.
- Bei Verhaltensänderungen verweist `--ref` auf die Spezifikation und ein
  erforderliches Spec-Delta liegt vor.

### Definition of Done

- Abnahmekriterien und erforderliche Tests sind erfüllt.
- Nachweise und Gate-Voten liegen im Backlog-Task.
- Die Dokumentation ist bei Bedarf aktualisiert und der Task ist abgeschlossen.

## CLI-Beispiel

```bash
backlog task create "{{task-titel}}" \
  --type {{cli-typ}} \
  -d "{{ergebnis-und-kontext}}" \
  -a @{{rolle}} \
  -p {{parent-id}} \
  --dep {{vorbedingung-id}} \
  --ref docs/SPECS.md \
  --doc {{dokumentationspfad}} \
  --ac "{{abnahmekriterium-1}}" \
  --ac "{{abnahmekriterium-2}}"
```

`-p`, `--dep` und `--doc` nur angeben, wenn sie zutreffen. Die CLI-Optionen
stehen in [task-management.md](../task-management.md).
