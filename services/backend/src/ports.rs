//! Port-Abstraktionen des Backends (`calc_backend::ports`).
//!
//! Definiert die Datenverträge und Schnittstellen, über die der Worker
//! Berechnungen speichert und Ergebnisse veröffentlicht. Die Fehlertypen
//! tragen eine deutsche Meldung und implementieren `Display`.

use std::fmt;

use calc_core::Decimal;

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
pub trait CalculationStore: Send + Sync {
    /// Persistiert eine validierte Berechnung samt Ergebnis und liefert den
    /// gespeicherten Datensatz inklusive Zeitstempel zurück.
    fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError>;
}

/// Veröffentlicht Ergebnisse und Fehlerereignisse (Redis-Abstraktion).
pub trait ResultPublisher: Send + Sync {
    /// Veröffentlicht einen erfolgreichen Stream-Eintrag.
    fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError>;

    /// Veröffentlicht ein Fehlerereignis für einen Auftrag.
    fn publish_error(&self, calculation_id: &str, detail: &str) -> Result<(), PublishError>;
}
