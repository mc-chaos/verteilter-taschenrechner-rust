//! TASK-71: Worker-Shutdown mit Deadline absichern.
//!
//! Vertrag, den dieser Test festnagelt (Vorgabe an den Smith):
//! - `Worker::shutdown_with_deadline(&self, deadline: Duration) -> ShutdownReport`
//!   wartet hoechstens `deadline` darauf, dass alle Concurrency-Permits frei
//!   werden, und kehrt danach zurueck.
//! - `ShutdownReport` meldet `completed: bool` (alle Tasks beendet) und
//!   `running_tasks: usize` (bei Ablauf der Frist noch laufende Tasks, also
//!   belegte Permits). `running_tasks` unterscheidet sich bewusst vom
//!   Pending-Zaehler `Worker::pending()`.
//!
//! Ohne Deadline blockiert `shutdown()` unbegrenzt auf `acquire_many`. Der
//! Test haelt einen `process_one`-Task im Store fest und belegt, dass die
//! Deadline-Variante nach Ablauf zurueckkehrt, den offenen Task meldet und
//! dabei keine Permits zurueckhaelt.

use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use calc_backend::domain::ValidatedCalculation;
use calc_backend::ports::{
    CalculationStore, CompletionStatus, PublishError, PublishedResult, ResultPublisher, StoreError,
    StoredCalculation,
};
use calc_backend::worker::{Worker, WorkerLimits};
use calc_core::{Decimal, Operator};
use tokio::sync::{mpsc, Notify};

const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";
const CREATED_AT: &str = "2026-12-06T12:00:00Z";

fn decimal(input: &str) -> Decimal {
    match Decimal::parse(input) {
        Ok(value) => value,
        Err(err) => panic!("Testeingabe {input:?} haette parsebar sein muessen: {err}"),
    }
}

fn operator_of(symbol: &str) -> Operator {
    match Operator::parse(symbol) {
        Ok(op) => op,
        Err(err) => panic!("Testoperator {symbol:?} haette parsebar sein muessen: {err}"),
    }
}

fn operator_symbol(op: &Operator) -> &'static str {
    match op {
        Operator::Add => "+",
        Operator::Sub => "-",
        Operator::Mul => "*",
        Operator::Div => "/",
    }
}

/// Gueltige, bereits validierte Rechnung 0.1 + 0.2.
fn valid_calculation() -> ValidatedCalculation {
    ValidatedCalculation {
        calculation_id: UUID.to_string(),
        operand_a: decimal("0.1"),
        operator: operator_of("+"),
        operand_b: decimal("0.2"),
    }
}

/// Store, dessen `insert` meldet, dass es begonnen hat, und dann bis zur
/// Freigabe blockiert. Der Task haelt waehrenddessen ein Semaphore-Permit.
struct BlockingStore {
    started: mpsc::UnboundedSender<&'static str>,
    release: Arc<Notify>,
}

#[async_trait]
impl CalculationStore for BlockingStore {
    async fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError> {
        let _ = self.started.send("insert:start");
        self.release.notified().await;
        Ok(StoredCalculation {
            calculation_id: calc.calculation_id().to_string(),
            operand_a: calc.operand_a().to_canonical_string(),
            operator: operator_symbol(calc.operator()).to_string(),
            operand_b: calc.operand_b().to_canonical_string(),
            result: result.to_canonical_string(),
            created_at: CREATED_AT.to_string(),
        })
    }

    async fn set_status(
        &self,
        _calculation_id: &str,
        _status: CompletionStatus,
    ) -> Result<(), StoreError> {
        Ok(())
    }
}

/// Publisher, der jeden Aufruf annimmt.
struct NoopPublisher;

#[async_trait]
impl ResultPublisher for NoopPublisher {
    async fn publish_result(&self, _entry: &PublishedResult) -> Result<(), PublishError> {
        Ok(())
    }

    async fn publish_error(
        &self,
        _calculation_id: &str,
        _traceparent: Option<&str>,
    ) -> Result<(), PublishError> {
        Ok(())
    }
}

/// Bei laufendem Task muss `shutdown_with_deadline` nach Ablauf der Frist
/// zurueckkehren und den offenen Task melden, statt unbegrenzt zu blockieren.
#[tokio::test(flavor = "multi_thread")]
async fn shutdown_respects_deadline_with_pending_tasks() {
    let (started_tx, mut started_rx) = mpsc::unbounded_channel();
    let release = Arc::new(Notify::new());
    let store = Arc::new(BlockingStore {
        started: started_tx,
        release: Arc::clone(&release),
    });
    let worker = Arc::new(Worker::new(
        store,
        Arc::new(NoopPublisher),
        WorkerLimits {
            max_concurrency: 1,
            max_pending: 4,
        },
    ));

    let running = {
        let worker = Arc::clone(&worker);
        tokio::spawn(async move { worker.process_one(valid_calculation(), None).await })
    };
    let event = started_rx
        .recv()
        .await
        .expect("Store-Aufruf haette starten muessen");
    assert_eq!(event, "insert:start");

    let started = Instant::now();
    let report = worker
        .shutdown_with_deadline(Duration::from_millis(100))
        .await;
    let elapsed = started.elapsed();

    assert!(
        elapsed >= Duration::from_millis(90),
        "shutdown muss auf die Frist warten, kehrte aber nach {elapsed:?} zurueck"
    );
    assert!(
        elapsed < Duration::from_secs(2),
        "shutdown muss nach Ablauf der Deadline zurueckkehren, wartete aber {elapsed:?}"
    );
    assert!(
        !report.completed,
        "bei laufendem Task darf shutdown nicht als abgeschlossen gelten"
    );
    assert_eq!(
        report.running_tasks, 1,
        "der noch laufende Task muss gemeldet werden"
    );

    // Nach der Freigabe muss der Worker wieder normal herunterfahren koennen:
    // die Deadline-Variante darf keine Permits zurueckhalten.
    release.notify_one();
    let report = worker.shutdown_with_deadline(Duration::from_secs(5)).await;
    assert!(
        report.completed,
        "nach Freigabe aller Tasks muss shutdown abschliessen"
    );
    assert_eq!(report.running_tasks, 0);

    running
        .await
        .expect("Task-Panic")
        .expect("process_one haette erfolgreich sein muessen");
}
