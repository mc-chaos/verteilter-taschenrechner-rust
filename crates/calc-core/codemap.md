# crates/calc-core/

## Responsibility

- Domänenkern `calc-core` (Lib-Name `calc_core`) der verteilten
  Taschenrechner-Anwendung, ohne HTTP-, DB- oder Prozessanbindung.
- Exakte Dezimalarithmetik, fachliche Fehler (`CalcError`), Operanden-
  und Operatorvertrag.
- SOAP-1.1-Protokoll, OTel-Hilfen, OTLP-Export und Perzentil-Schätzung.
- Quelle der Wahrheit für Meldungen und Grenzwerte aus `docs/SPECS.md`.
- Laufzeitabhängigkeiten: `num-bigint`, `quick-xml`, `uuid` und die
  `opentelemetry`-Familie (SDK, OTLP).

## Design

- `Cargo.toml` definiert das Paket `calc-core` (Edition 2021) mit
  `src/lib.rs` als Bibliothekswurzel.
- `lib.rs` hält die vier Kernmodule privat (`decimal`, `error`,
  `operand`, `operator`) und stellt `otel`, `otlp`, `percentile`,
  `soap` öffentlich bereit.
- Öffentliche API über Re-Exports in `lib.rs`: `Decimal`,
  `CalcError`, `Operand`, `Operator`.
- Kein `main`-Einstieg, keine Binärziele: reine Bibliotheks-Crate.
- Aufbau der Module: siehe [src/codemap.md](src/codemap.md).

## Flow

- Eingabe `&str` → `Decimal::parse`/`parse_operand` → `Decimal` oder
  `CalcError`.
- Rechnung: `Decimal::{add,sub,mul,div}` → `quantize` →
  `to_canonical_string`/`Display`.
- SOAP: Request-Bytes → `NsReader` → Envelope → Body → Struct;
  Antwort/Fault/WSDL → Serialisierung → String.
- Telemetrie: `otlp::init` → globale Provider; Aufzeichnung ist ohne
  gesetzte Signale ein No-op.
- Perzentile: Bucket-Zählungen → `percentile` → Schätzwert → Gauge.

## Integration

- Pfadabhängigkeit `calc-core = { path = "../../crates/calc-core" }`
  in `services/backend`, `services/frontend` und `tests/Cargo.toml`.
- Tests: `tests/guard_cases.rs` ist ein Integrationstest gegen die
  öffentliche API (Regressionsfälle zu Rundung und Formatierung des
  `Decimal`, TASK-13). `tests/` hat keinen eigenen Codemap-Eintrag;
  Details der Testfälle stehen in den Doc-Kommentaren der Tests.
