# crates/calc-core/src/

## Responsibility

- Domänenkern `calc_core` ohne HTTP-, DB- oder Prozessanbindung.
- Exakte Dezimalarithmetik, fachliche Fehler, Operanden- und
  Operatorvertrag.
- SOAP-1.1-Protokoll, OTel-Hilfen, OTLP-Export, Perzentil-Schätzung.
- Quelle der Wahrheit für Meldungen und Grenzwerte aus `docs/SPECS.md`.

## Design

- `Decimal`: Newtype aus `num_bigint::BigInt` (Mantisse) und `u32`
  (Skala); Wert = `mantissa / 10^scale`.
  - `add`/`sub` skalieren auf die größere Skala, `mul` addiert Skalen –
    alle exakt.
  - `div` und `quantize` runden einmalig auf `TARGET_SCALE = 10` mit
    `ROUND_HALF_UP` (Ties von Null weg, auch negativ).
  - `parse` lehnt `NaN`/`Inf` ab; `parse_operand` bildet den
    `Operand`-Vertrag ab und prüft Struktur, Nachkommastellen (max. 10)
    und Betrag (max. `1e12`).
- `CalcError`: Enum mit acht Varianten, `Display` liefert deutsche
  Meldungen, `std::error::Error` ist implementiert.
- `Operand<'a>`: neutraler Vertrag `Text(&str)`, `Bool(bool)`,
  `Unsupported`; der Kern lehnt Nicht-Text ab.
- `Operator`: Enum `Add|Sub|Mul|Div`, `parse` akzeptiert nur
  `+`, `-`, `*`, `/` ohne stilles Fallback.
- `otel`: `TraceParent` validiert W3C-`traceparent` (Längen,
  Kleinbuchstaben-Hex, Version `ff`, Null-IDs), `SpanLink` und
  `sqlcommenter_comment` für PostgreSQL.
- `otlp`: einmaliger Export je Prozess über `OnceLock<Signals>`;
  `ExportConfig::from_env`, `init` setzt globale Provider, meldende
  Exporter-Hüllen geben Fehler an `stderr`, `shutdown` flusht.
- `soap`: `quick-xml::NsReader` ohne DTD/DOCTYPE, Strukturprüfung über
  Namespace und Tiefe; `SoapError` mit `SoapFaultCode::Client|Server`.
- `percentile`: reine Funktion, lineare Interpolation im getroffenen
  Bucket, Ergebnis auf `[min, max]` geklemmt, `None` bei leerer
  Verteilung.

## Flow

- Eingabe `&str` → `Decimal::parse`/`parse_operand` → `Decimal` oder
  `CalcError`.
- Rechnung: `Decimal::{add,sub,mul,div}` → `quantize` →
  `to_canonical_string`/`Display` (Festkomma, keine Endnullen, `0`
  statt negativer Null).
- SOAP-Request: Bytes → `NsReader` → Envelope → Body →
  `SubmitCalculationRequest` → vier Felder in Reihenfolge →
  UUID-Prüfung → Struct.
- SOAP-Antwort/Fault/WSDL: Struct bzw. Werte → `format!`-Serialisierung
  mit `xml_escape` → String.
- Telemetrie: `init` → globale Provider; `record_counter`,
  `record_histogram`, `record_gauge`, `record_span`, `emit_log`
  schreiben nur bei gesetztem `SIGNALS`, sonst No-op.
- Perzentile: Bucket-Zählungen → `percentile` → Schätzwert → Gauge-Export.

## Integration

- Abhängigkeit: `services/backend` und `services/frontend` über
  `calc-core = { path = "../../crates/calc-core" }`; ebenso
  `tests/Cargo.toml`.
- Öffentliche API: Re-Exports in `lib.rs` (`Decimal`, `CalcError`,
  `Operand`, `Operator`) und Module `otel`, `otlp`, `percentile`,
  `soap`.
- Backend: `Decimal`/`Operator`/`CalcError` in `domain.rs` und
  `ports.rs`; SOAP-Parser und -Builder in `server.rs`; `otel`, `otlp`,
  `percentile` in `telemetry.rs`, `worker.rs` und
  `adapters/postgres_store.rs`.
- Frontend: `Decimal`/`Operand`/`CalcError` in `api.rs`; SOAP in
  `soap_client.rs` und `ports.rs`; `otel`, `otlp`, `percentile` in
  `telemetry.rs` und `db_reader.rs`.
