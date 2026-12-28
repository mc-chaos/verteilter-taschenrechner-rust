# Vorlage für einen Entscheidungstask

[README.md](../../README.md) → [docs/index.md](../index.md) →
**templates/decision.md**

Ein Entscheidungstask dokumentiert eine Architektur- oder Produktentscheidung.
Die CLI-Ebene steht in [Task-Management](../task-management.md); ADR- und
PDR-Aufbau zeigen die Vorlagen
[adr.md](adr.md) und [pdr.md](pdr.md).

## Felder

- **Titel:** `[decision] {{entscheidungstitel}}`.
- **CLI-Typ:** `task`.
- **Assignee:** `{{rolle}}`.
- **Dokument:** `--doc` verweist auf den ADR oder PDR unter `docs/`.
- **Referenzen:** `--ref` verweist auf Spezifikation und relevante Quellen.
- **Auslösender Task:** Im Record steht die ID dieses Tasks.

## Beschreibung und Abnahmekriterien

### Frage und Kontext

{{entscheidungsfrage-rahmenbedingungen-und-betroffener-bereich}}

### Abnahmekriterien

- {{auswahl-und-begruendung-sind-im-record-dokumentiert}}
- {{record-nennt-die-task-id-und-ist-im-index-verlinkt}}
- {{auswirkungen-auf-vertraege-oder-tests-sind-benannt}}

Die Entscheidung und ihre Begründung gehören in den Record. Der Task verknüpft
ihn mit der Arbeit und den Abnahmekriterien.

## CLI-Beispiel

```bash
backlog task create "[decision] {{entscheidungstitel}}" \
  --type task \
  -d "{{entscheidungsfrage-und-kontext}}" \
  -a @{{rolle}} \
  --doc docs/adr-NNN-{{kurztitel}}.md \
  --ref docs/SPECS.md \
  --ac "{{entscheidung-und-record-sind-nachvollziehbar}}" \
  --ac "{{record-nennt-task-id-und-ist-im-index}}"
```
