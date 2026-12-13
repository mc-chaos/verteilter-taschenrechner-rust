# Testautomatisierung mit Robot Framework (ATDD)

[README](../README.md) → [docs/index.md](index.md) → **robotframework-atdd.md**

Beschreibung eines optionalen Beispielmusters für **Acceptance Test
Driven Development (ATDD)** mit
[Robot Framework](https://github.com/robotframework/robotframework).

Das Beispielverzeichnis `examples/atdd-pricing/` ist in diesem Repository
**nicht vorhanden**; die folgenden Angaben beschreiben ein Muster, das
bei Bedarf neu anzulegen ist, und keinen ausführbaren Bestand. Wer das
Muster nicht braucht, entfernt diese Datei und ihren Eintrag im Index.

## Idee (ATDD)

1. Akzeptanzkriterium fachlich formulieren.
2. Akzeptanztest als lesbares Robot-Szenario schreiben (zuerst rot).
3. Minimale Implementierung bauen, bis der Test grün ist.
4. Refactoren, Tests grün halten.

## Struktur des Beispiels

- `examples/atdd-pricing/pyproject.toml` — eigene Projektkonfiguration mit
  `robotframework` als Entwicklungsabhängigkeit
- `examples/atdd-pricing/uv.lock` — eigene Lockdatei des Beispiels
- `examples/atdd-pricing/src/pricing_demo/pricing.py` — minimales
  Demo-Testobjekt (Rabattberechnung)
- `examples/atdd-pricing/tests/acceptance/*.robot` — fachliche
  Akzeptanzszenarien (Given/When/Then)
- `examples/atdd-pricing/tests/acceptance/resources/*.resource` —
  wiederverwendbare Keywords und Variablen
- `examples/atdd-pricing/tests/acceptance/lib/*.py` — kleine
  Glue-Keyword-Library zum Testobjekt
- `examples/atdd-pricing/reports/` — Robot-Ausgaben (`log.html`,
  `report.html`, `output.xml`), nicht versioniert

Das Beispiel hat eine eigene `pyproject.toml` und `uv.lock`,
damit das Beispiel seine Abhängigkeiten lokal führt. Eine
`pyproject.toml` an der Repository-Wurzel existiert in
diesem Repository nicht; die Versionsquelle ist
`Cargo.toml` (siehe [SPECS.md](SPECS.md#14-quellen) und
[workflow.md](workflow.md#4-versionierung)).

## Demo-Testobjekt

Beispiel-Domäne: Rabattberechnung (`berechne_endpreis`).

Akzeptanzkriterium (Beispiel): „Als Vertrieb möchte ich für VIP-Kunden 10 %
Rabatt, damit der Endpreis korrekt ist."
Umgesetzt in `examples/atdd-pricing/tests/acceptance/rabatt.robot`.

## Ausführen

Nach Neuanlage des Beispielverzeichnisses:

```bash
cd examples/atdd-pricing
uv sync
uv run robot --pythonpath src -d reports tests/acceptance
```

Hinweis: Das Demo-Testobjekt liegt unter `src/` und ist kein installiertes
Paket. Deshalb wird `--pythonpath src` beim Robot-Lauf mitgegeben.

## Editor-Unterstützung

Optional: [robotframework-lsp](https://github.com/robocorp/robotframework-lsp)
ist der Language Server für Robot Framework (Autovervollständigung, Navigation,
Diagnose). Das Beispiel installiert ihn nicht mit. Ein Projekt, das ihn braucht,
beschafft ihn projektlokal im Beispielverzeichnis:

```bash
cd examples/atdd-pricing
uv add --dev robotframework-lsp
uv run robotframework_ls
```

Bezugsquelle und Aufruf pflegt [tools.md](tools.md); wie ein Language Server in
`opencode.jsonc` eingebunden wird, beschreibt [lsp.md](lsp.md).

## Neues Akzeptanzszenario ergänzen

1. Neues Szenario in
    `examples/atdd-pricing/tests/acceptance/<feature>.robot` anlegen.
2. Fachliche Keywords in `resources/*.resource` ergänzen oder wiederverwenden.
3. Glue-Keyword in `examples/atdd-pricing/tests/acceptance/lib/*.py` nur bei
    Bedarf erweitern.
4. Test rot sehen, dann minimale Umsetzung in
    `examples/atdd-pricing/src/pricing_demo/` bauen.
