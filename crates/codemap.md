# crates/

## Responsibility

- Ablage der wiederverwendbaren Rust-Bibliotheken des Workspace.
- Mitglieder laut `Cargo.toml`: `crates/calc-core`; die Dienste
  `services/backend` und `services/frontend` liegen außerhalb dieses
  Ordners, beziehen die Bibliotheken aber über Pfad-Abhängigkeiten.

## Design

- Ein Unterordner je Crate, jede mit eigenem `Cargo.toml` und eigener
  `codemap.md`.
- Crates hier sind anbindungsfrei: keine HTTP-, DB- oder Prozessschicht,
  nur Domäne und Protokollbausteine.
- Die Dienste hängen von diesen Crates ab, nie umgekehrt.

## Flow

- `services/*` und `tests/` binden die Crates per
  `calc-core = { path = "../../crates/calc-core" }` ein.
- Innerhalb einer Crate führt der Weg von `src/` über die Re-Exports in
  `lib.rs` zur öffentlichen API.

## Integration

- `calc-core/` – Domänenkern (Lib-Name `calc_core`): exakte
  Dezimalarithmetik, Fehler, Operanden-/Operatorvertrag, SOAP-1.1,
  OTel/OTLP, Perzentile.
  Siehe [calc-core/codemap.md](calc-core/codemap.md) und
  [calc-core/src/codemap.md](calc-core/src/codemap.md).
