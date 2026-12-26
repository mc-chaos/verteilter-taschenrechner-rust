//! Port-Abstraktionen des Backends (`calc_backend::ports`).
//!
//! Definiert die Datenverträge und asynchronen Schnittstellen, über die der
//! Worker Berechnungen speichert und Ergebnisse veröffentlicht. Die
//! Fehlertypen tragen eine deutsche Meldung und implementieren `Display`.
//! Zusätzlich liegen hier die exakten Redis-Stream-Feldverträge aus
//! `docs/SPECS.md` Abschnitt 5.

use std::fmt;

use async_trait::async_trait;
use calc_core::redis_stream::{error_code, field, status};
use calc_core::{Decimal, Operator};

use crate::domain::ValidatedCalculation;

/// Persistierter Datensatz einer Berechnung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCalculation {
    /// UUID des Auftrags.
    pub calculation_id: String,
    /// Erster Operand als Festkommastring.
    pub operand_a: String,
    /// Rechenoperator (`+`, `-`, `*` oder `/`).
    pub operator: String,
    /// Zweiter Operand als Festkommastring.
    pub operand_b: String,
    /// Ergebnis als Festkommastring.
    pub result: String,
    /// UTC-ISO-8601-Zeitstempel mit `Z`-Suffix.
    pub created_at: String,
}

/// Eigentümer-Kontext einer Berechnung aus dem geprüften Token.
///
/// `sub` ist der autoritative Subjekt-Claim, `name` dient nur der Anzeige.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner {
    /// Autoritativer Subjekt-Claim.
    pub sub: String,
    /// Anzeigename (Claim oder `sub`).
    pub name: String,
    /// `true`, wenn das Token die Rolle `admin` trägt.
    pub is_admin: bool,
}

/// Abschlussstatus eines `calculation`-Eintrags (docs/design-auth.md §9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionStatus {
    /// Berechnung erfolgreich abgeschlossen.
    Done,
    /// Berechnung oder Veröffentlichung fehlgeschlagen.
    Error,
    /// Kein Ergebnis im Wartefenster; nur für den Eigentümer lesbar.
    Timeout,
}

impl CompletionStatus {
    /// Datenbankwert des Status.
    pub fn as_str(self) -> &'static str {
        match self {
            CompletionStatus::Done => "done",
            CompletionStatus::Error => "error",
            CompletionStatus::Timeout => "timeout",
        }
    }
}

/// Zu veröffentlichendes Ergebnis für den Redis-Stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedResult {
    /// UUID des Auftrags.
    pub calculation_id: String,
    /// Erster Operand als Festkommastring.
    pub operand_a: String,
    /// Rechenoperator.
    pub operator: String,
    /// Zweiter Operand als Festkommastring.
    pub operand_b: String,
    /// Ergebnis als Festkommastring.
    pub result: String,
    /// UTC-ISO-8601-Zeitstempel mit `Z`-Suffix.
    pub created_at: String,
    /// W3C-`traceparent` des SOAP-Aufrufs, falls vorhanden.
    pub traceparent: Option<String>,
}

/// Fehler beim Speichern einer Berechnung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError {
    message: String,
}

impl StoreError {
    /// Erzeugt einen Speicherfehler mit der übergebenen deutschen Meldung.
    pub fn new(message: String) -> Self {
        Self { message }
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for StoreError {}

/// Fehler beim Veröffentlichen eines Ergebnisses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishError {
    message: String,
}

impl PublishError {
    /// Erzeugt einen Veröffentlichungsfehler mit der übergebenen deutschen Meldung.
    pub fn new(message: String) -> Self {
        Self { message }
    }
}

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PublishError {}

/// Speichert validierte Berechnungen (PostgreSQL-Abstraktion).
#[async_trait]
pub trait CalculationStore: Send + Sync {
    /// Persistiert eine validierte Berechnung samt Ergebnis und liefert den
    /// gespeicherten Datensatz inklusive Zeitstempel zurück.
    async fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError>;

    /// Persistiert wie [`insert`](Self::insert) und reicht zusätzlich den
    /// W3C-`traceparent` an die Datenbank weiter (SQLCommenter). Die
    /// Standardimplementierung ignoriert ihn; ein Adapter mit
    /// Trace-Propagation überschreibt sie.
    async fn insert_with_trace(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
        traceparent: Option<&calc_core::otel::TraceParent>,
    ) -> Result<StoredCalculation, StoreError> {
        let _ = traceparent;
        self.insert(calc, result).await
    }

    /// Persistiert eine Berechnung mit Eigentümer und Abschlussstatus.
    ///
    /// Die Standardimplementierung lehnt ab: Ein Adapter, der nur
    /// [`insert`](Self::insert) kennt, darf Eigentümer und Status nicht
    /// stillschweigend verwerfen. `PostgresStore` überschreibt sie.
    async fn insert_owned(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
        owner: &Owner,
        status: CompletionStatus,
    ) -> Result<StoredCalculation, StoreError> {
        let _ = (calc, result, owner, status);
        Err(StoreError::new(
            "Dieser Store unterstützt keine eigentümerbezogene Persistenz.".to_string(),
        ))
    }

    /// Setzt den Status eines bereits gespeicherten Eintrags.
    ///
    /// Die Standardimplementierung lehnt ab; `PostgresStore` überschreibt sie.
    async fn set_status(
        &self,
        calculation_id: &str,
        status: CompletionStatus,
    ) -> Result<(), StoreError> {
        let _ = (calculation_id, status);
        Err(StoreError::new(
            "Dieser Store unterstützt keine Statusänderung.".to_string(),
        ))
    }
}

/// Veröffentlicht Ergebnisse und Fehlerereignisse (Redis-Abstraktion).
#[async_trait]
pub trait ResultPublisher: Send + Sync {
    /// Veröffentlicht einen erfolgreichen Stream-Eintrag.
    async fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError>;

    /// Veröffentlicht ein Fehlerereignis für einen Auftrag.
    async fn publish_error(
        &self,
        calculation_id: &str,
        traceparent: Option<&str>,
    ) -> Result<(), PublishError>;
}

/// Fehler-Detailzeile des Rechenfehlers (SPECS §5, fix, ohne rohen
/// Store-Fehlertext).
const ERROR_DETAIL: &str = "Berechnung fehlgeschlagen";

/// Fehler-Detailzeile des Publikationsfehlers (SPECS §5, fix).
const PUBLISH_ERROR_DETAIL: &str = "Veröffentlichung fehlgeschlagen";

/// Art eines Fehlerereignisses im Ergebnis-Stream.
///
/// Rechen- und Publikationsfehler tragen einen eigenen `error_code`, damit
/// das Frontend sie unterscheiden kann, ohne die SPECS-§5-Feldreihenfolge zu
/// ändern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamErrorKind {
    /// Die Berechnung oder ihre Speicherung ist fehlgeschlagen.
    Calculation,
    /// Das Ergebnis konnte nicht veröffentlicht werden.
    Publication,
}

impl StreamErrorKind {
    /// `error_code` des Stream-Eintrags.
    fn error_code(self) -> &'static str {
        match self {
            StreamErrorKind::Calculation => error_code::INTERNAL,
            StreamErrorKind::Publication => error_code::PUBLISH,
        }
    }

    /// Detailzeile des Stream-Eintrags.
    fn detail(self) -> &'static str {
        match self {
            StreamErrorKind::Calculation => ERROR_DETAIL,
            StreamErrorKind::Publication => PUBLISH_ERROR_DETAIL,
        }
    }
}

/// Stream-Felder eines Fehlerereignisses in exakter SPECS-§5-Reihenfolge:
/// `status=error`, `error_code`, `detail`, `traceparent`.
/// `calculation_id` dient dem Aufrufer als Stream-Key und ist kein Feld.
pub fn error_stream_fields_for(
    kind: StreamErrorKind,
    calculation_id: &str,
    traceparent: Option<&str>,
) -> Vec<(String, String)> {
    let _ = calculation_id;
    vec![
        (field::STATUS.to_string(), status::ERROR.to_string()),
        (field::ERROR_CODE.to_string(), kind.error_code().to_string()),
        (field::DETAIL.to_string(), kind.detail().to_string()),
        (
            field::TRACEPARENT.to_string(),
            traceparent.unwrap_or("").to_string(),
        ),
    ]
}

/// Stream-Felder eines Rechenfehlers in exakter SPECS-§5-Reihenfolge:
/// `status=error`, `error_code=INTERNAL_ERROR`, `detail`, `traceparent`.
pub fn error_stream_fields(
    calculation_id: &str,
    traceparent: Option<&str>,
) -> Vec<(String, String)> {
    error_stream_fields_for(StreamErrorKind::Calculation, calculation_id, traceparent)
}

/// Stream-Felder eines Erfolgsergebnisses in exakter SPECS-§5-Reihenfolge:
/// `status=ok`, `calculation_id`, `operand_a`, `operator`, `operand_b`,
/// `result`, `created_at`, `traceparent`. Ohne `traceparent` ist das Feld
/// leer, bleibt aber vorhanden.
pub fn result_stream_fields(entry: &PublishedResult) -> Vec<(String, String)> {
    vec![
        (field::STATUS.to_string(), status::OK.to_string()),
        (
            field::CALCULATION_ID.to_string(),
            entry.calculation_id.clone(),
        ),
        (field::OPERAND_A.to_string(), entry.operand_a.clone()),
        (field::OPERATOR.to_string(), entry.operator.clone()),
        (field::OPERAND_B.to_string(), entry.operand_b.clone()),
        (field::RESULT.to_string(), entry.result.clone()),
        (field::CREATED_AT.to_string(), entry.created_at.clone()),
        (
            field::TRACEPARENT.to_string(),
            entry.traceparent.clone().unwrap_or_default(),
        ),
    ]
}

/// Symbol eines Rechenoperators.
pub(crate) fn operator_symbol(operator: &Operator) -> &'static str {
    match operator {
        Operator::Add => "+",
        Operator::Sub => "-",
        Operator::Mul => "*",
        Operator::Div => "/",
    }
}
