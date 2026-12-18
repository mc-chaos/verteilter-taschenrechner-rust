//! TASK-72: Ein Absturz des vom SOAP-Handler gestarteten Worker-Tasks nach der
//! 202-Antwort darf nicht unsichtbar bleiben.
//!
//! Der Handler antwortet mit 202 (Accepted), bevor der Worker die Berechnung
//! uebernimmt. Stirbt der Worker-Task in diesem Fenster (Panic, Abbruch), wird
//! das bisher nirgends sichtbar: Das Frontend wartet bis zum 5000-ms-Timeout.
//!
//! Vertrag, den dieser Test festnagelt (Vorgabe an den Smith):
//! - Endet der per `tokio::spawn` gestartete Worker-Task, ohne ein Ergebnis zu
//!   liefern (hier: Panic im Store), muss der Handler-Pfad ein Fehlerereignis
//!   fuer die `calculation_id` veroeffentlichen (`publish_error`) und den
//!   `traceparent` des SOAP-Aufrufs durchreichen - genau wie auf anderen
//!   Fehlerpfaden. Damit erhaelt das Frontend eine Fehlermeldung statt nur
//!   den Timeout (Abnahmekriterium #1).
//! - Es darf kein Erfolgsergebnis veroeffentlicht werden.
//! - Gilt fuer beide 202-Pfade: `handle_soap` und `handle_soap_owned`.
//!
//! Der DB-Status wird hier bewusst nicht gefordert: Der Absturz liegt vor dem
//! Store-Commit, es existiert kein Eintrag, den man auf `error` setzen
//! koennte. Entscheidend ist das Fehlerereignis, das das Frontend erreicht.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use calc_backend::auth::Identity;
use calc_backend::domain::ValidatedCalculation;
use calc_backend::ports::{
    CalculationStore, CompletionStatus, Owner, PublishError, PublishedResult, ResultPublisher,
    StoreError, StoredCalculation,
};
use calc_backend::server::{handle_soap, handle_soap_owned, AppState};
use calc_backend::worker::{Worker, WorkerLimits};
use calc_core::Decimal;

const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";
const TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
const ENDPOINT: &str = "http://backend:8001/ws/calculator";
const ENV_NS: &str = "http://schemas.xmlsoap.org/soap/envelope/";
const CALC_NS: &str = "urn:verteilter-taschenrechner:soap:v1";
const CRASH_MESSAGE: &str = "simulierter Absturz des Worker-Tasks nach der 202-Antwort";

// ---------------------------------------------------------------------
// Hilfsfunktionen: SOAP-Request ohne stille Fallbacks
// ---------------------------------------------------------------------

fn envelope(body: &str) -> String {
    format!(
        "<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"><soapenv:Body>{body}</soapenv:Body></soapenv:Envelope>"
    )
}

fn submit_element(fields: &str) -> String {
    format!(
        "<calc:SubmitCalculationRequest xmlns:calc=\"{CALC_NS}\">{fields}</calc:SubmitCalculationRequest>"
    )
}

fn field(name: &str, value: &str) -> String {
    format!("<calc:{name}>{value}</calc:{name}>")
}

/// Gueltiger SOAP-Request 0.1 + 0.2 mit der festen Test-UUID.
fn valid_request_xml() -> String {
    envelope(&submit_element(&format!(
        "{}{}{}{}",
        field("calculation_id", UUID),
        field("operand_a", "0.1"),
        field("operator", "+"),
        field("operand_b", "0.2"),
    )))
}

// ---------------------------------------------------------------------
// Deterministische Fakes
// ---------------------------------------------------------------------

/// Store, dessen Persistenz-Aufrufe mit einem Panic enden - stellvertretend
/// fuer jeden Absturz im Worker-Task. `set_status` wird aufgezeichnet.
#[derive(Default)]
struct CrashStore {
    statuses: Mutex<Vec<(String, CompletionStatus)>>,
}

#[async_trait]
impl CalculationStore for CrashStore {
    async fn insert(
        &self,
        _calc: &ValidatedCalculation,
        _result: &Decimal,
    ) -> Result<StoredCalculation, StoreError> {
        panic!("{CRASH_MESSAGE}");
    }

    async fn insert_owned(
        &self,
        _calc: &ValidatedCalculation,
        _result: &Decimal,
        _owner: &Owner,
        _status: CompletionStatus,
    ) -> Result<StoredCalculation, StoreError> {
        panic!("{CRASH_MESSAGE}");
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

/// Publisher, der Fehler- und Erfolgsereignisse aufzeichnet.
#[derive(Default)]
struct RecordingPublisher {
    errors: Mutex<Vec<(String, Option<String>)>>,
    results: Mutex<Vec<PublishedResult>>,
}

#[async_trait]
impl ResultPublisher for RecordingPublisher {
    async fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError> {
        self.results.lock().unwrap().push(entry.clone());
        Ok(())
    }

    async fn publish_error(
        &self,
        calculation_id: &str,
        traceparent: Option<&str>,
    ) -> Result<(), PublishError> {
        self.errors
            .lock()
            .unwrap()
            .push((calculation_id.to_string(), traceparent.map(str::to_string)));
        Ok(())
    }
}

fn state_with(worker: Worker) -> AppState {
    AppState {
        worker: Some(Arc::new(worker)),
        soap_endpoint: ENDPOINT.to_string(),
    }
}

fn test_identity() -> Identity {
    Identity {
        sub: "test-sub".to_string(),
        name: "Test".to_string(),
        roles: vec!["user".to_string()],
    }
}

/// Wartet bis zu 5 s auf das erwartete Fehlerereignis und schlaegt sonst
/// sichtbar fehl (kein stiller Durchlauf, wenn das Ereignis ausbleibt).
async fn warte_auf_fehlerereignis(publisher: &RecordingPublisher) {
    let erwartet = vec![(UUID.to_string(), Some(TRACEPARENT.to_string()))];
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let aufgezeichnet = publisher.errors.lock().unwrap().clone();
        if !aufgezeichnet.is_empty() {
            assert_eq!(
                aufgezeichnet, erwartet,
                "nach dem Worker-Absturz muss genau ein Fehlerereignis mit calculation_id und traceparent veroeffentlicht werden"
            );
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "Nach dem Worker-Absturz wurde kein Fehlerereignis veroeffentlicht: Das Frontend wartet bis zum 5000-ms-Timeout. publish_result-Aufrufe: {}",
            publisher.results.lock().unwrap().len()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// ---------------------------------------------------------------------
// Die beiden 202-Pfade
// ---------------------------------------------------------------------

/// Panic im Worker-Task nach der 202-Antwort von `handle_soap`: Das
/// Fehlerereignis muss veroeffentlicht werden.
#[tokio::test(flavor = "multi_thread")]
async fn worker_absturz_nach_202_veroeffentlicht_fehlerereignis() {
    let store = Arc::new(CrashStore::default());
    let publisher = Arc::new(RecordingPublisher::default());
    let worker = Worker::new(Arc::clone(&store), Arc::clone(&publisher), WorkerLimits::default());
    let state = state_with(worker);

    let response = handle_soap(&state, valid_request_xml().as_bytes(), Some(TRACEPARENT));
    assert_eq!(
        response.status, 202,
        "ein gueltiger Auftrag wird sofort angenommen"
    );

    warte_auf_fehlerereignis(&publisher).await;
    assert!(
        publisher.results.lock().unwrap().is_empty(),
        "ein abgestuerzter Task darf kein Erfolgsergebnis veroeffentlichen"
    );
}

/// Dasselbe fuer den authentifizierten Pfad `handle_soap_owned`.
#[tokio::test(flavor = "multi_thread")]
async fn worker_absturz_nach_202_im_authentifizierten_pfad_veroeffentlicht_fehlerereignis() {
    let store = Arc::new(CrashStore::default());
    let publisher = Arc::new(RecordingPublisher::default());
    let worker = Worker::new(Arc::clone(&store), Arc::clone(&publisher), WorkerLimits::default());
    let state = state_with(worker);
    let identity = test_identity();

    let response = handle_soap_owned(
        &state,
        valid_request_xml().as_bytes(),
        Some(TRACEPARENT),
        &identity,
    );
    assert_eq!(
        response.status, 202,
        "ein gueltiger Auftrag wird sofort angenommen"
    );

    warte_auf_fehlerereignis(&publisher).await;
    assert!(
        publisher.results.lock().unwrap().is_empty(),
        "ein abgestuerzter Task darf kein Erfolgsergebnis veroeffentlichen"
    );
}
