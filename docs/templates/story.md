# Vorlage für eine Story

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/story.md**

Eine Story beschreibt ein nutzer- oder fachlich sichtbares Ergebnis innerhalb
eines Epics. Hierarchie und zulässige Typen stehen in
[Task-Management](../task-management.md#hierarchie-und-task-typen).

## Felder

- **Titel:** `[story] {{story-titel}}`.
- **CLI-Typ:** `task`.
- **Parent-Epic:** `{{epic-task-id}}`, verknüpft mit `-p`.
- **Assignee:** `{{rolle}}`.
- **Referenzen:** `--ref` auf Spezifikation und relevante Quellen.

## Beschreibung

### Nutzen und Ergebnis

{{nutzer-oder-fachlicher-bedarf-und-ergebnis}}

### Abnahmekriterien

- {{einzeln-prüfbares-story-kriterium-1}}
- {{einzeln-prüfbares-story-kriterium-2}}

### Definition of Ready

- Nutzen und prüfbare Kriterien sind beschrieben.
- Epic, Abhängigkeiten und nachweisführende Tasks sind benannt.

### Definition of Done

- Zugeordnete Tasks stehen auf `Done`.
- Story-Kriterien sind nachgewiesen.

Keine Kommas in einzelnen `--ac`-Werten verwenden. Details zu Parent und
Abnahmekriterien stehen in [Task-Management](../task-management.md).

## CLI-Beispiel

```bash
backlog task create "[story] {{story-titel}}" \
  --type task \
  -d "{{story-nutzen-und-kontext}}" \
  -p <epic-id> \
  -a @{{rolle}} \
  --ref docs/SPECS.md \
  --ac "{{story-kriterium-1}}" \
  --ac "{{story-kriterium-2}}"
```
