# Vorlage für ein Epic

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/epic.md**

Ein Epic bündelt ein größeres Ergebnis in Stories. Die Projekt-Hierarchie steht
in [Task-Management](../task-management.md).

## Felder

- **Titel:** `[epic] {{epic-titel}}`.
- **CLI-Typ:** `task`.
- **Assignee:** `{{rolle}}`.
- **Referenzen:** `--ref` verweist auf die Spezifikation und Quellen.
- **Abnahmekriterien:** einzeln und prüfbar formulieren.

## Beschreibung

### Ziel, Umfang und Ergebnis

{{epic-ziel-kontext-umfang-und-ergebnis}}

### Abnahmekriterien

- {{einzeln-prüfbares-epic-kriterium-1}}
- {{einzeln-prüfbares-epic-kriterium-2}}

### Definition of Ready

- Ziel, Umfang und nachweisbares Ergebnis sind beschrieben.
- Die erforderlichen Stories und Abhängigkeiten sind benannt.

### Definition of Done

- Die zugeordneten Stories stehen auf `Done`.
- Das Epic-Ergebnis ist anhand der Abnahmekriterien nachgewiesen.

## CLI-Beispiel

```bash
backlog task create "[epic] {{epic-titel}}" \
  --type task \
  -d "{{epic-ziel-und-kontext}}" \
  -a @{{rolle}} \
  --ref docs/SPECS.md \
  --ac "{{epic-kriterium-1}}" \
  --ac "{{epic-kriterium-2}}"
```
