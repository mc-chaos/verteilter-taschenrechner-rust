# src/

## Responsibility

Die Wurzel-Crate `verteilter-taschenrechner` ist bewusst leer: `src/lib.rs`
enthält nur einen Doc-Kommentar und keinen Code. Sie ist kein Re-Export und
kein Platzhalter für spätere Logik im Wurzelverzeichnis, sondern markiert
das Workspace-Layout. Die fachliche Logik liegt vollständig in den
Mitglieds-Crates unter `crates/` und `services/`.

## Design

- `Cargo.toml` im Wurzelverzeichnis definiert `[package]` und zugleich
  `[workspace]` mit `resolver = "2"`.
- Workspace-Mitglieder: `crates/calc-core`, `services/backend`,
  `services/frontend`. `tests` ist ausgeschlossen, weil es eine eigene
  Test-Crate ist.
- `[lib] path = "src/lib.rs"` hält die Wurzel-Crate kompilierbar, ohne
  Inhalt zu erzeugen.
- Der Domänenkern `calc-core` (Lib-Name `calc_core`) exportiert `Decimal`,
  `CalcError`, `Operand` und `Operator` sowie die Module `otel`, `otlp`,
  `percentile` und `soap`.

## Flow

Es fließt kein Datenstrom durch `src/`: Die Wurzel-Lib hat keine Funktionen
und keine Abhängigkeiten. Kontrollfluss und Datenverarbeitung beginnen erst
in den Mitgliedern. `services/backend` und `services/frontend` nutzen den
Kern `calc-core`; die Wurzel-Crate ist an diesem Fluss nicht beteiligt.

## Integration

- Die Wurzel hält das Workspace zusammen und trägt die gemeinsame
  `Cargo.lock` und das `target`-Verzeichnis.
- `crates/calc-core` ist die geteilte Domänenbibliothek; die Services
  hängen von ihr ab.
- `tests/` ist ausgeschlossen und wird separat mit
  `--manifest-path tests/Cargo.toml` getestet.
- Änderungen an dieser Datei gehören in der Regel den Lanes, die das
  Workspace-Layout anfassen; `src/` selbst wird selten berührt.
