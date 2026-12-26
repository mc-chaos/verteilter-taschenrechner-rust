//! Redis-Stream-Protokollkonstanten (`docs/SPECS.md` §5).
//!
//! Producer (Backend) und Consumer (Frontend) teilen Stream-Key, Feldnamen
//! und Grenzwerte. Die Konstanten halten den Vertrag an einer Stelle; die
//! Reihenfolge der Felder bleibt Sache der serialisierenden Funktionen.

/// Präfix des Stream-Keys je Auftrag: `calc:result:<calculation_id>`.
pub const STREAM_KEY_PREFIX: &str = "calc:result:";

/// Baut den Stream-Key eines Auftrags.
pub fn stream_key(calculation_id: &str) -> String {
    format!("{STREAM_KEY_PREFIX}{calculation_id}")
}

/// Maximale Stream-Länge: `XADD ... MAXLEN 1`.
pub const STREAM_MAXLEN: u64 = 1;

/// Gültigkeitsdauer eines Streams in Sekunden: `EXPIRE ... 60`.
pub const STREAM_TTL_SECONDS: u64 = 60;

/// Blockierzeit eines `XREAD` in Millisekunden.
pub const XREAD_BLOCK_MILLIS: u64 = 5000;

/// Start-ID eines `XREAD`.
pub const XREAD_START_ID: &str = "0-0";

/// Feldnamen eines Stream-Eintrags.
pub mod field {
    pub const STATUS: &str = "status";
    pub const CALCULATION_ID: &str = "calculation_id";
    pub const OPERAND_A: &str = "operand_a";
    pub const OPERATOR: &str = "operator";
    pub const OPERAND_B: &str = "operand_b";
    pub const RESULT: &str = "result";
    pub const CREATED_AT: &str = "created_at";
    pub const TRACEPARENT: &str = "traceparent";
    pub const ERROR_CODE: &str = "error_code";
    pub const DETAIL: &str = "detail";
}

/// Werte des `status`-Feldes.
pub mod status {
    pub const OK: &str = "ok";
    pub const ERROR: &str = "error";
}

/// Werte des `error_code`-Feldes.
pub mod error_code {
    /// Rechenfehler im Backend.
    pub const INTERNAL: &str = "INTERNAL_ERROR";
    /// Fehler beim Publizieren des Stream-Eintrags.
    pub const PUBLISH: &str = "PUBLISH_ERROR";
}
