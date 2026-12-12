//! Asynchroner Worker des Backends (`calc_backend::worker`).
//!
//! Der Worker berechnet eine validierte Rechnung, persistiert zuerst im Store
//! und veröffentlicht erst nach erfolgreichem Commit das Ergebnis
//! (`docs/SPECS.md` Abschnitt 5). Parallelität und die Anzahl angenommener,
//! noch laufender Tasks sind durch `WorkerLimits` begrenzt.

use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use calc_core::Operator;

use crate::domain::ValidatedCalculation;
use crate::ports::{CalculationStore, PublishedResult, ResultPublisher};

/// Grenzen für Worker-Parallelität und Pending-Limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkerLimits {
    /// Maximal gleichzeitig ausgeführte Tasks (Standard 16).
    pub max_concurrency: usize,
    /// Maximal angenommene, noch laufende Tasks (Standard 128).
    pub max_pending: usize,
}

impl Default for WorkerLimits {
    fn default() -> Self {
        Self {
            max_concurrency: 16,
            max_pending: 128,
        }
    }
}

/// Fehler beim Annehmen eines Auftrags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmitError {
    /// Das Pending-Limit ist erschöpft.
    PendingLimitReached,
}

impl fmt::Display for SubmitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SubmitError::PendingLimitReached => {
                f.write_str("Der Berechnungsdienst ist ausgelastet; bitte später erneut versuchen.")
            }
        }
    }
}

impl std::error::Error for SubmitError {}

/// Fehler bei der Verarbeitung eines bereits angenommenen Auftrags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessError {
    message: String,
}

impl ProcessError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ProcessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ProcessError {}

/// Reservierter Pending-Platz, der beim Drop automatisch freigegeben wird.
pub struct WorkerPermit {
    pending: Arc<AtomicUsize>,
}

impl Drop for WorkerPermit {
    fn drop(&mut self) {
        self.pending.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Hintergrund-Worker: berechnet, speichert und veröffentlicht Ergebnisse.
pub struct Worker {
    store: Arc<dyn CalculationStore>,
    publisher: Arc<dyn ResultPublisher>,
    limits: WorkerLimits,
    pending: Arc<AtomicUsize>,
}

impl Worker {
    /// Erzeugt einen Worker mit Store, Publisher und Limits.
    ///
    /// Generisch über die konkreten Store-/Publisher-Typen, damit Aufrufer
    /// `Arc::clone(&store)` direkt übergeben können und die Unsized-Koerzion
    /// zu `Arc<dyn …>` innerhalb des Konstruktors erfolgt.
    pub fn new<S, P>(store: Arc<S>, publisher: Arc<P>, limits: WorkerLimits) -> Self
    where
        S: CalculationStore + 'static,
        P: ResultPublisher + 'static,
    {
        Self {
            store,
            publisher,
            limits,
            pending: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Verarbeitet eine validierte Berechnung synchron.
    ///
    /// Reihenfolge: erst `store.insert`, danach `publisher.publish_result`.
    /// Bei einem Store-Fehler wird `publish_error` mit der Store-Meldung
    /// aufgerufen und `Err` zurückgegeben; bei einem Publisher-Fehler wird
    /// `Err` zurückgegeben (SPECS §5: kein bestätigter Ergebnisweg).
    pub fn process_one(
        &self,
        calc: ValidatedCalculation,
        traceparent: Option<&str>,
    ) -> Result<(), ProcessError> {
        let result = match calc.compute() {
            Ok(result) => result,
            Err(err) => {
                let detail = err.to_string();
                let _ = self.publisher.publish_error(calc.calculation_id(), &detail);
                return Err(ProcessError::new(detail));
            }
        };

        let stored = match self.store.insert(&calc, &result) {
            Ok(stored) => stored,
            Err(err) => {
                let detail = err.to_string();
                let _ = self.publisher.publish_error(calc.calculation_id(), &detail);
                return Err(ProcessError::new(detail));
            }
        };

        let entry = PublishedResult {
            calculation_id: calc.calculation_id().to_string(),
            operand_a: calc.operand_a().to_canonical_string(),
            operator: operator_symbol(calc.operator()).to_string(),
            operand_b: calc.operand_b().to_canonical_string(),
            result: result.to_canonical_string(),
            created_at: stored.created_at.clone(),
            traceparent: traceparent.map(str::to_string),
        };

        self.publisher
            .publish_result(&entry)
            .map_err(|err| ProcessError::new(err.to_string()))
    }

    /// Anzahl der aktuell reservierten Pending-Plätze.
    pub fn pending(&self) -> usize {
        self.pending.load(Ordering::SeqCst)
    }

    /// Reserviert einen Pending-Platz, sofern das Pending-Limit es zulässt.
    ///
    /// Das zurückgegebene `WorkerPermit` gibt den Platz beim Drop wieder frei.
    pub fn try_reserve(&self) -> Result<WorkerPermit, SubmitError> {
        loop {
            let current = self.pending.load(Ordering::SeqCst);
            if current >= self.limits.max_pending {
                return Err(SubmitError::PendingLimitReached);
            }
            if self
                .pending
                .compare_exchange(current, current + 1, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                return Ok(WorkerPermit {
                    pending: Arc::clone(&self.pending),
                });
            }
        }
    }
}

/// Symbol eines Rechenoperators.
fn operator_symbol(operator: &Operator) -> &'static str {
    match operator {
        Operator::Add => "+",
        Operator::Sub => "-",
        Operator::Mul => "*",
        Operator::Div => "/",
    }
}
