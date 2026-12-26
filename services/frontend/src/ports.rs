//! Port-Abstraktionen des Frontends (`calc_frontend::ports`).
//!
//! Definiert die Datenverträge und asynchronen Schnittstellen, über die die
//! REST-Handler mit Backend-Client (gRPC), Redis-XREAD, PostgreSQL-Verlauf,
//! Health und OTLP-Gateway kommunizieren.

use std::fmt;

use async_trait::async_trait;
use calc_core::otel::TraceParent;
use calc_core::soap::SubmitCalculationRequest;

/// Backend-Client-Fehler: `Rejected` (Backend lehnt ab) oder `Transport`
/// (Transport-/Server-/Deadline-Fehler).
#[derive(Debug)]
pub enum BackendError {
    /// Backend lehnt den Auftrag ab (gRPC `INVALID_ARGUMENT`).
    Rejected(String),
    /// Transport-, Server- oder Deadline-Fehler.
    Transport(String),
}

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackendError::Rejected(message) | BackendError::Transport(message) => {
                f.write_str(message)
            }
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
    /// Vom Backend publiziertes Fehlerereignis der Berechnung.
    ErrorEvent,
    /// Vom Backend publiziertes Fehlerereignis der Veröffentlichung.
    PublicationErrorEvent,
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

/// Serverseitig ermittelter Eigentuemer-Kontext fuer Historien-Abfragen.
///
/// `sub` stammt aus dem geprueften Token, nie aus dem Request
/// (docs/SPECS.md §15, FR-03/FR-06).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryOwner {
    /// Autoritativer Subjekt-Claim.
    pub sub: String,
    /// `true`, wenn die Rolle `admin` im Token steht.
    pub is_admin: bool,
}

impl HistoryOwner {
    /// Erzeugt den Eigentuemer-Kontext.
    pub fn new(sub: impl Into<String>, is_admin: bool) -> Self {
        Self {
            sub: sub.into(),
            is_admin,
        }
    }
}

/// Sendet Berechnungsauftraege per gRPC an das Backend.
#[async_trait]
pub trait BackendClient: Send + Sync {
    /// Sendet einen Auftrag; das Ergebnis kommt ausschliesslich ueber den Stream.
    async fn submit(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
    ) -> Result<(), BackendError>;

    /// Sendet einen Auftrag mit Bearer-Token an das Backend.
    ///
    /// Die Standardimplementierung meldet den fehlenden Auth-Support
    /// ausdruecklich, statt das Token still zu verwerfen.
    async fn submit_authenticated(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
        bearer: &str,
    ) -> Result<(), BackendError> {
        let _ = (request, traceparent, bearer);
        Err(BackendError::Transport(
            "Der Backend-Client unterstützt keine authentifizierten Aufrufe.".to_string(),
        ))
    }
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

    /// Liefert die für `owner` sichtbaren Einträge.
    ///
    /// Rolle `user`: die neuesten 10 eigenen; Rolle `admin`: Union der
    /// neuesten 10 je Nutzer, hoechstens 30 Zeilen (docs/SPECS.md §15,
    /// FR-06). Die Standardimplementierung meldet fehlenden Support
    /// ausdruecklich, statt ungefiltert zu antworten.
    async fn latest_for(
        &self,
        owner: &HistoryOwner,
        traceparent: Option<&TraceParent>,
    ) -> Result<Vec<HistoryEntry>, HistoryError> {
        let _ = (owner, traceparent);
        Err(HistoryError::new(
            "Der Historien-Reader unterstützt keine Eigentümer-Filterung.".to_string(),
        ))
    }

    /// Liest einen einzelnen Eintrag, wenn `owner` ihn sehen darf.
    ///
    /// `None` steht fuer „nicht vorhanden oder nicht sichtbar“ und wird
    /// einheitlich als `404` beantwortet (docs/SPECS.md §15, FR-06).
    async fn find_result(
        &self,
        calculation_id: &str,
        owner: &HistoryOwner,
    ) -> Result<Option<HistoryEntry>, HistoryError> {
        let _ = (calculation_id, owner);
        Err(HistoryError::new(
            "Der Historien-Reader unterstützt keinen Einzelabruf.".to_string(),
        ))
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

    /// Leitet ein Signal mit dem `Authorization`-Header des Aufrufers weiter.
    ///
    /// Die Standardimplementierung ignoriert den Header; der HTTP-Forwarder
    /// reicht ihn an den Collector durch (nginx tut dasselbe).
    async fn forward_with_authorization(
        &self,
        signal: Signal,
        content_type: &str,
        body: &[u8],
        authorization: Option<&str>,
    ) -> Result<u16, ForwardError> {
        let _ = authorization;
        self.forward(signal, content_type, body).await
    }
}
