//! Asynchroner Worker des Backends (`calc_backend::worker`).
//!
//! Der Worker berechnet eine validierte Rechnung, persistiert zuerst im Store
//! und veröffentlicht erst nach erfolgreichem Commit das Ergebnis
//! (`docs/SPECS.md` Abschnitt 5). Die gleichzeitige Ausführung ist durch ein
//! Semaphore begrenzt; die Anzahl angenommener, noch laufender Tasks durch das
//! Pending-Limit. `shutdown` wartet höchstens eine Frist darauf, dass alle
//! laufenden Tasks abgeschlossen sind, und meldet andernfalls, wie viele noch
//! laufen.

use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::Semaphore;

use calc_core::otel::TraceParent;

use crate::domain::ValidatedCalculation;
use crate::ports::{
    operator_symbol, CalculationStore, CompletionStatus, Owner, PublishedResult, ResultPublisher,
};
use crate::telemetry::{self, CalculationStatus, ComputeSpan};

/// Standard-Wartefenster auf ein Ergebnis (docs/SPECS.md §5: 5000 ms).
pub const DEFAULT_RESULT_WAIT: Duration = Duration::from_millis(5000);

/// Standard-Deadline, die [`Worker::shutdown`] auf laufende Tasks wartet.
pub const DEFAULT_SHUTDOWN_DEADLINE: Duration = Duration::from_secs(30);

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

/// Ergebnis eines [`Worker::shutdown_with_deadline`]-Aufrufs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownReport {
    /// `true`, wenn alle laufenden Tasks innerhalb der Frist abgeschlossen wurden.
    pub completed: bool,
    /// Bei Ablauf der Frist noch laufende Tasks (belegte Concurrency-Permits).
    pub running_tasks: usize,
}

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
    semaphore: Arc<Semaphore>,
    result_wait: Duration,
}

impl Worker {
    /// Erzeugt einen Worker mit Store, Publisher und Limits.
    ///
    /// Generisch über die konkreten Store-/Publisher-Typen, damit Aufrufer
    /// `Arc::clone(&store)` direkt übergeben können und die Unsized-Koerzion
    /// zu `Arc<dyn …>` innerhalb des Konstruktors erfolgt. Das Wartefenster
    /// für Ergebnisse ist [`DEFAULT_RESULT_WAIT`].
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
            semaphore: Arc::new(Semaphore::new(limits.max_concurrency)),
            result_wait: DEFAULT_RESULT_WAIT,
        }
    }

    /// Setzt das Wartefenster, nach dem ein Ergebnis als `timeout` gilt.
    pub fn with_result_wait(mut self, result_wait: Duration) -> Self {
        self.result_wait = result_wait;
        self
    }

    /// Veröffentlicht ein Fehlerereignis für einen Auftrag.
    ///
    /// Ein fehlgeschlagener Publikationsversuch wird gemeldet statt
    /// verschluckt; einen bestätigten Ergebnisweg gibt es dann nicht
    /// (SPECS §5).
    pub(crate) async fn publish_error(&self, calculation_id: &str, traceparent: Option<&str>) {
        if let Err(err) = self
            .publisher
            .publish_error(calculation_id, traceparent)
            .await
        {
            eprintln!(
                "Fehlerereignis für {calculation_id} konnte nicht veröffentlicht werden: {err}"
            );
        }
    }

    /// Verarbeitet eine validierte Berechnung asynchron.
    ///
    /// Reihenfolge: erst `store.insert`, danach `publisher.publish_result`.
    /// Das Semaphore-Permit wird über die gesamte Dauer gehalten, sodass
    /// höchstens `max_concurrency` Tasks gleichzeitig laufen. Bei einem
    /// Store-Fehler wird `publish_error` (ohne den rohen Fehlertext)
    /// aufgerufen und `Err` zurückgegeben; bei einem Publisher-Fehler wird
    /// `Err` zurückgegeben (SPECS §5: kein bestätigter Ergebnisweg).
    pub async fn process_one(
        &self,
        calc: ValidatedCalculation,
        traceparent: Option<&str>,
    ) -> Result<(), ProcessError> {
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|_| ProcessError::new("Der Worker wurde beendet."))?;

        let operator = operator_symbol(calc.operator()).to_string();
        let trace_parent = traceparent.and_then(TraceParent::parse);
        let result = {
            let _span =
                ComputeSpan::start_in_trace(calc.calculation_id(), &operator, trace_parent.clone());
            match calc.compute() {
                Ok(result) => result,
                Err(err) => {
                    telemetry::record_calculation(&operator, CalculationStatus::Rejected);
                    self.publish_error(calc.calculation_id(), traceparent).await;
                    return Err(ProcessError::new(err.to_string()));
                }
            }
        };

        let stored = match self
            .store
            .insert_with_trace(&calc, &result, trace_parent.as_ref())
            .await
        {
            Ok(stored) => stored,
            Err(err) => {
                telemetry::record_calculation(&operator, CalculationStatus::Error);
                self.publish_error(calc.calculation_id(), traceparent).await;
                return Err(ProcessError::new(err.to_string()));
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

        match self.publisher.publish_result(&entry).await {
            Ok(()) => {
                telemetry::record_calculation(&operator, CalculationStatus::Ok);
                Ok(())
            }
            Err(err) => {
                telemetry::record_calculation(&operator, CalculationStatus::Error);
                match self
                    .store
                    .set_status(calc.calculation_id(), CompletionStatus::Error)
                    .await
                {
                    Ok(()) => Err(ProcessError::new(err.to_string())),
                    Err(status_err) => Err(ProcessError::new(format!(
                        "{err}; Status konnte nicht auf error gesetzt werden: {status_err}"
                    ))),
                }
            }
        }
    }

    /// Verarbeitet eine validierte Berechnung für einen authentifizierten
    /// Eigentümer.
    ///
    /// Wie [`process_one`](Self::process_one), persistiert aber
    /// `owner_sub`, `owner_name` und den Abschlussstatus. Überschreitet die
    /// Verarbeitung seit der Annahme das Wartefenster, wird der Eintrag mit
    /// Status `timeout` gespeichert und nicht mehr veröffentlicht: Der
    /// wartende Aufrufer hat bereits abgebrochen, der Eintrag ist nur für den
    /// Eigentümer lesbar. Schlägt nach erfolgreichem Store die
    /// Veröffentlichung fehl, wird der gespeicherte Eintrag auf `error`
    /// gesetzt.
    pub async fn process_one_owned(
        &self,
        calc: ValidatedCalculation,
        traceparent: Option<&str>,
        owner: Owner,
        accepted_at: Instant,
    ) -> Result<(), ProcessError> {
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|_| ProcessError::new("Der Worker wurde beendet."))?;

        let operator = operator_symbol(calc.operator()).to_string();
        let trace_parent = traceparent.and_then(TraceParent::parse);
        let result = {
            let _span =
                ComputeSpan::start_in_trace(calc.calculation_id(), &operator, trace_parent.clone());
            match calc.compute() {
                Ok(result) => result,
                Err(err) => {
                    telemetry::record_calculation(&operator, CalculationStatus::Rejected);
                    self.publish_error(calc.calculation_id(), traceparent).await;
                    return Err(ProcessError::new(err.to_string()));
                }
            }
        };

        let timed_out = accepted_at.elapsed() >= self.result_wait;
        let status = if timed_out {
            CompletionStatus::Timeout
        } else {
            CompletionStatus::Done
        };
        let stored = match self
            .store
            .insert_owned(&calc, &result, &owner, status)
            .await
        {
            Ok(stored) => stored,
            Err(err) => {
                telemetry::record_calculation(&operator, CalculationStatus::Error);
                self.publish_error(calc.calculation_id(), traceparent).await;
                return Err(ProcessError::new(err.to_string()));
            }
        };

        if timed_out {
            telemetry::record_calculation(&operator, CalculationStatus::Error);
            return Ok(());
        }

        let entry = PublishedResult {
            calculation_id: calc.calculation_id().to_string(),
            operand_a: calc.operand_a().to_canonical_string(),
            operator: operator_symbol(calc.operator()).to_string(),
            operand_b: calc.operand_b().to_canonical_string(),
            result: result.to_canonical_string(),
            created_at: stored.created_at.clone(),
            traceparent: traceparent.map(str::to_string),
        };

        match self.publisher.publish_result(&entry).await {
            Ok(()) => {
                telemetry::record_calculation(&operator, CalculationStatus::Ok);
                Ok(())
            }
            Err(err) => {
                telemetry::record_calculation(&operator, CalculationStatus::Error);
                match self
                    .store
                    .set_status(calc.calculation_id(), CompletionStatus::Error)
                    .await
                {
                    Ok(()) => Err(ProcessError::new(err.to_string())),
                    Err(status_err) => Err(ProcessError::new(format!(
                        "{err}; Status konnte nicht auf error gesetzt werden: {status_err}"
                    ))),
                }
            }
        }
    }

    /// Wartet höchstens die Standard-Deadline, bis alle laufenden Tasks
    /// abgeschlossen sind.
    ///
    /// Delegiert an [`shutdown_with_deadline`](Self::shutdown_with_deadline)
    /// mit [`DEFAULT_SHUTDOWN_DEADLINE`].
    pub async fn shutdown(&self) {
        self.shutdown_with_deadline(DEFAULT_SHUTDOWN_DEADLINE).await;
    }

    /// Wartet höchstens `deadline`, bis alle laufenden Tasks abgeschlossen sind.
    ///
    /// Erwirbt sämtliche Concurrency-Permits; das gelingt erst, wenn kein
    /// `process_one`-Aufruf mehr ein Permit hält. Läuft die Frist ab, kehrt die
    /// Methode zurück, ohne ein Permit zurückzuhalten, und meldet die noch
    /// laufenden Tasks.
    pub async fn shutdown_with_deadline(&self, deadline: Duration) -> ShutdownReport {
        let permits = self
            .semaphore
            .acquire_many(self.limits.max_concurrency as u32);
        match tokio::time::timeout(deadline, permits).await {
            Ok(Ok(permits)) => {
                drop(permits);
                ShutdownReport {
                    completed: true,
                    running_tasks: 0,
                }
            }
            Ok(Err(_)) | Err(_) => ShutdownReport {
                completed: false,
                running_tasks: self.running_tasks(),
            },
        }
    }

    /// Anzahl der aktuell belegten Concurrency-Permits.
    fn running_tasks(&self) -> usize {
        self.limits
            .max_concurrency
            .saturating_sub(self.semaphore.available_permits())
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
