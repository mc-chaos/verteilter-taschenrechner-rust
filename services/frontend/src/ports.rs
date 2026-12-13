//! Port-Abstraktionen des Frontends (`calc_frontend::ports`).
//!
//! Definiert die Datenverträge und asynchronen Schnittstellen, über die die
//! REST-Handler mit SOAP-Client, Redis-XREAD, PostgreSQL-Verlauf, Health und
//! OTLP-Gateway kommunizieren.

use std::fmt;

use async_trait::async_trait;
use calc_core::otel::TraceParent;
use calc_core::soap::SubmitCalculationRequest;

/// SOAP-Client-Fehler: `Fault` (Client-Fault) oder `Transport`
/// (Transport-/Envelope-/Server-Fehler).
#[derive(Debug)]
pub enum SoapError {
    /// Client-Fault (vom Backend abgelehnt).
    Fault(String),
    /// Transport-, Envelope- oder Server-Fehler.
    Transport(String),
}

impl fmt::Display for SoapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SoapError::Fault(message) | SoapError::Transport(message) => f.write_str(message),
        }
    }
}

/// Ein über den Redis-Stream gelesenes Ergebnis (alle sieben Nutzfelder).
pub struct StreamResult {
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
    /// W3C-`traceparent` des Backend-Aufrufs.
    pub traceparent: String,
}

/// Ergebnis eines XREAD-Wartevorgangs.
pub enum StreamOutcome {
    /// Erfolgreich gelesenes Ergebnis.
    Result(StreamResult),
    /// Vom Backend publiziertes Fehlerereignis.
    ErrorEvent,
    /// Kein Eintrag innerhalb des Wartefensters.
    Timeout,
}

/// Ein Verlaufseintrag aus PostgreSQL.
#[derive(Debug, Clone)]
pub struct HistoryEntry {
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
}

/// OTLP-Signalarten.
#[derive(Clone, Copy)]
pub enum Signal {
    /// Traces (`/otel/v1/traces`).
    Traces,
    /// Metriken (`/otel/v1/metrics`).
    Metrics,
    /// Logs (`/otel/v1/logs`).
    Logs,
}

macro_rules! error_type {
    ($name:ident) => {
        /// Fehler mit deutscher Meldung.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name {
            message: String,
        }

        impl $name {
            /// Erzeugt den Fehler mit der übergebenen Meldung.
            pub fn new(message: String) -> Self {
                Self { message }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.message)
            }
        }

        impl std::error::Error for $name {}
    };
}

error_type!(RedisError);
error_type!(HistoryError);
error_type!(ForwardError);

/// Sendet Berechnungsaufträge per SOAP an das Backend.
#[async_trait]
pub trait SoapClient: Send + Sync {
    /// Sendet einen Auftrag; das Ergebnis kommt ausschließlich über den Stream.
    async fn submit(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
    ) -> Result<(), SoapError>;
}

/// Liest Stream-Ergebnisse per Redis-XREAD.
#[async_trait]
pub trait ResultReader: Send + Sync {
    /// Wartet auf das Ergebnis eines Auftrags.
    async fn read_result(&self, calculation_id: &str) -> Result<StreamOutcome, RedisError>;
}

/// Liest den Verlauf aus PostgreSQL.
#[async_trait]
pub trait HistoryReader: Send + Sync {
    /// Liefert die neuesten Einträge, sortiert und begrenzt.
    async fn latest(&self) -> Result<Vec<HistoryEntry>, HistoryError>;

    /// Liest den Verlauf und reicht den W3C-`traceparent` an die Datenbank
    /// weiter (SQLCommenter). Die Standardimplementierung ignoriert ihn.
    async fn latest_with_trace(
        &self,
        traceparent: Option<&TraceParent>,
    ) -> Result<Vec<HistoryEntry>, HistoryError> {
        let _ = traceparent;
        self.latest().await
    }
}

/// Prüft die Readiness von Datenbank, Redis und Collector.
#[async_trait]
pub trait HealthChecker: Send + Sync {
    /// PostgreSQL erreichbar?
    async fn db_ok(&self) -> bool;
    /// Redis erreichbar?
    async fn redis_ok(&self) -> bool;
    /// Collector erreichbar?
    async fn collector_ok(&self) -> bool;
}

/// Leitet OTLP-Requests an den Collector weiter.
#[async_trait]
pub trait OtelForwarder: Send + Sync {
    /// Leitet ein Signal weiter und liefert den Upstream-Status.
    async fn forward(
        &self,
        signal: Signal,
        content_type: &str,
        body: &[u8],
    ) -> Result<u16, ForwardError>;
}
