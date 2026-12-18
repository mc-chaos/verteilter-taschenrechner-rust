//! TASK-70: Ein fehlgeschlagener Publish nach erfolgreichem DB-Commit darf
//! keinen unerklaerten DB-Eintrag ohne Ergebnisweg hinterlassen.
//!
//! Geprueft wird an der Schnittstelle von `Worker::process_one`: Scheitert
//! `publisher.publish_result`, muss der bereits gespeicherte Eintrag auf
//! `CompletionStatus::Error` gesetzt werden (wie in `process_one_owned`,
//! docs/SPECS.md §5). Der Test zeichnet die Statusaenderungen im Store auf und
//! fordert exakt einen Aufruf `set_status(<calculation_id>, Error)`.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use calc_backend::domain::ValidatedCalculation;
use calc_backend::ports::{
    CalculationStore, CompletionStatus, PublishError, PublishedResult, ResultPublisher, StoreError,
    StoredCalculation,
};
use calc_backend::worker::{Worker, WorkerLimits};
use calc_core::{Decimal, Operator};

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

/// Store, der nur `insert` und `set_status` kennt. Jede Statusaenderung wird
/// aufgezeichnet und akzeptiert; `insert_with_trace` faellt auf `insert`
/// zurueck.
#[derive(Default)]
struct StatusRecordingStore {
    statuses: Mutex<Vec<(String, CompletionStatus)>>,
}

#[async_trait]
impl CalculationStore for StatusRecordingStore {
    async fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError> {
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
        calculation_id: &str,
        status: CompletionStatus,
    ) -> Result<(), StoreError> {
        self.statuses
            .lock()
            .unwrap()
            .push((calculation_id.to_string(), status));
        Ok(())
    }
}

/// Publisher, dessen `publish_result` immer scheitert.
struct FailingPublisher;

#[async_trait]
impl ResultPublisher for FailingPublisher {
    async fn publish_result(&self, _entry: &PublishedResult) -> Result<(), PublishError> {
        Err(PublishError::new("Redis nicht erreichbar.".to_string()))
    }

    async fn publish_error(
        &self,
        _calculation_id: &str,
        _traceparent: Option<&str>,
    ) -> Result<(), PublishError> {
        Ok(())
    }
}

/// Nach einem Publish-Fehler muss der gespeicherte Eintrag auf `error` stehen.
/// Ohne den `set_status`-Aufruf bleibt er als erfolgreich gespeichert liegen,
/// obwohl kein Ergebnisweg existiert.
#[tokio::test]
async fn process_one_publish_failure_marks_stored_entry_as_error() {
    let store = Arc::new(StatusRecordingStore::default());
    let publisher = Arc::new(FailingPublisher);
    let worker = Worker::new(Arc::clone(&store), publisher, WorkerLimits::default());

    let outcome = worker.process_one(valid_calculation(), None).await;
    assert!(
        outcome.is_err(),
        "Publish-Fehler muss process_one fehlschlagen lassen"
    );

    assert_eq!(
        *store.statuses.lock().unwrap(),
        vec![(UUID.to_string(), CompletionStatus::Error)],
        "nach Publish-Fehler muss der gespeicherte Eintrag auf error gesetzt werden"
    );
}
