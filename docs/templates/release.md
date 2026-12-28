# Vorlage für einen Release-Task

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/release.md**

Dieses Template erfasst Release-Arbeit als Backlog-Task. Ein eigener
Release-Branch- oder Tool-Ablauf ist in der Projektdokumentation nicht
festgelegt. Maßgeblich sind [Workflow](../workflow.md) und
[SemVer](../workflow.md#4-versionierung).

## Felder und Prüfpunkte

- **Titel:** `{{release-ergebnis}}`.
- **CLI-Typ:** `chore`.
- **Assignee:** `{{rolle}}`.
- **Versionsquelle:** erste vorhandene Quelle in dieser Reihenfolge:
  `[package].version` in `Cargo.toml`, `pyproject.toml`, `package.json`,
  `VERSION`.
- **Zielversion:** `{{X.Y.Z}}`; Tagformat: `v{{X.Y.Z}}`.

## Umfang und Abnahmekriterien

### Release-Umfang

{{umfang-und-relevante-aenderungen}}

### Abnahmekriterien

- Zielversion und Tag entsprechen der festgelegten Versionsquelle.
- `CHANGELOG.md` ist im Keep-a-Changelog-Format aktualisiert.
- Änderungen durchlaufen den normalen Workflow und die vorgeschriebenen Gates.

## CLI-Beispiel

```bash
backlog task create "{{release-ergebnis}}" \
  --type chore \
  -d "{{umfang-und-zielversion}}" \
  -a @{{rolle}} \
  --ref docs/workflow.md#4-versionierung \
  --ac "{{versionsquelle-und-zielversion-sind-abgeglichen}}" \
  --ac "{{changelog-ist-aktualisiert}}" \
  --ac "{{tag-entspricht-vollstaendig-der-version}}"
```
