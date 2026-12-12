//! TASK-16: Backend-Vertrag `calc_backend` (domain, ports, worker, server).
//!
//! Roter Test gegen den API-Vertrag aus dem Task (Orchestrator-Entscheidung):
//! festkomma-synchroner, testbarer Kern; die echte axum/DB/Redis-Verdrahtung
//! liegt außerhalb dieses Vertrags. Geprüft werden Input/Output und
//! Fehlerfälle an der Schnittstelle, die wörtlichen Meldungen aus
//! docs/SPECS.md §4/§5 und die Reihenfolge „erst Store, dann Publish“ (§5).
//!
//! Fakes sind deterministisch: `FakeStore`/`FakePublisher` protokollieren die
//! Aufrufreihenfolge in einem gemeinsamen `Mutex<Vec<String>>` und zeichnen
//! die übergebenen Payloads auf. Der Store liefert einen festen Zeitstempel
//! `CREATED_AT`, damit die Weiterreiche des Store-Zeitstempels in
//! `PublishedResult` prüfbar ist.
//!
//! Prover-Entscheidungen, wo der Vertrag die Form offenlässt (dem Smith als
//! Implementierungsvorgabe gemeldet):
//! - `StoreError::new(String)` und `PublishError::new(String)` als
//!   Konstruktor mit Meldung; der Vertrag garantiert nur `Display`.
//! - `PublishedResult.traceparent` ist `Option<String>` (Eingabe ist
//!   `Option<&str>`); alle übrigen Felder sind `String`.
//! - Die Getter von `ValidatedCalculation` liefern Referenzen
//!   (`&str` bzw. `&Decimal`/`&Operator`).
//! - Antwort-`Content-Type` ist exakt `text/xml` (SPECS §4: „Antworten:
//!   text/xml“).
//!
//! Bewusst keine `unwrap`/`unwrap_err` auf `Result<_, ProcessError>`,
//! `Result<_, SubmitError>` oder `Result<ValidatedCalculation, _>`: Der
//! Vertrag garantiert für diese Typen weder `Debug` noch `PartialEq`.
//! Fehlertexte werden über `Display` verglichen, nie verschluckt.

use std::sync::{Arc, Mutex};

use calc_backend::domain::ValidatedCalculation;
use calc_backend::ports::{
    CalculationStore, PublishError, PublishedResult, ResultPublisher, StoreError, StoredCalculation,
};
use calc_backend::server::{handle_healthz, handle_soap, handle_wsdl, AppState};
use calc_backend::worker::{Worker, WorkerLimits};
use calc_core::soap::SubmitCalculationRequest;
use calc_core::{Decimal, Operator};

const ENV_NS: &str = "http://schemas.xmlsoap.org/soap/envelope/";
const CALC_NS: &str = "urn:verteilter-taschenrechner:soap:v1";
const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";
const TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
const CREATED_AT: &str = "2026-12-06T12:00:00Z";
const ENDPOINT: &str = "http://backend:8001/ws/calculator";

const SECURITY_MESSAGE: &str =
    "SOAP-Envelope ist nicht wohlgeformt oder wurde aus Sicherheitsgründen abgewiesen.";
const DIVISION_BY_ZERO_MESSAGE: &str = "Null ist als Divisor nicht erlaubt.";
const BUSY_MESSAGE: &str =
    "Der Berechnungsdienst ist ausgelastet; bitte später erneut versuchen.";
const UNINITIALIZED_MESSAGE: &str = "Der Berechnungsdienst ist nicht initialisiert.";

// ---------------------------------------------------------------------
// Hilfsfunktionen: Kern-Typen und SOAP-XML ohne stille Fallbacks
// ---------------------------------------------------------------------

fn decimal(input: &str) -> Decimal {
    match Decimal::parse(input) {
        Ok(value) => value,
        Err(err) => panic!("Testeingabe {input:?} hätte parsebar sein müssen: {err}"),
    }
}

fn operator_of(symbol: &str) -> Operator {
    match Operator::parse(symbol) {
        Ok(op) => op,
        Err(err) => panic!("Testoperator {symbol:?} hätte parsebar sein müssen: {err}"),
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

fn submit_request(operand_a: &str, operator: &str, operand_b: &str) -> SubmitCalculationRequest {
    SubmitCalculationRequest {
        calculation_id: UUID.to_string(),
        operand_a: operand_a.to_string(),
        operator: operator.to_string(),
        operand_b: operand_b.to_string(),
    }
}

fn validated_ok(label: &str, request: &SubmitCalculationRequest) -> ValidatedCalculation {
    match ValidatedCalculation::from_request(request) {
        Ok(calc) => calc,
        Err(err) => panic!("{label} hätte gültig sein müssen: {err}"),
    }
}

/// `from_request` muss mit exakt der erwarteten Meldung ablehnen.
fn validated_err(label: &str, request: &SubmitCalculationRequest, expected_message: &str) {
    match ValidatedCalculation::from_request(request) {
        Err(err) => assert_eq!(
            err.to_string(),
            expected_message,
            "Fehlermeldung für {label}"
        ),
        Ok(_) => panic!("{label} hätte abgelehnt werden müssen"),
    }
}

fn compute_ok(label: &str, calc: &ValidatedCalculation) -> Decimal {
    match calc.compute() {
        Ok(value) => value,
        Err(err) => panic!("{label} hätte berechenbar sein müssen: {err}"),
    }
}

/// Gültige, bereits validierte Rechnung 0.1 + 0.2 für die Worker-Tests.
fn valid_calculation() -> ValidatedCalculation {
    ValidatedCalculation {
        calculation_id: UUID.to_string(),
        operand_a: decimal("0.1"),
        operator: operator_of("+"),
        operand_b: decimal("0.2"),
    }
}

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

fn request_xml(operand_a: &str, operator: &str, operand_b: &str) -> String {
    envelope(&submit_element(&format!(
        "{}{}{}{}",
        field("calculation_id", UUID),
        field("operand_a", operand_a),
        field("operator", operator),
        field("operand_b", operand_b),
    )))
}

fn valid_request_xml() -> String {
    request_xml("0.1", "+", "0.2")
}

// ---------------------------------------------------------------------
// Deterministische Fakes mit Aufrufreihenfolge-Protokoll
// ---------------------------------------------------------------------

/// Fake-Store: protokolliert "store", zeichnet die Eingaben als
/// `StoredCalculation` auf und liefert einen festen Zeitstempel.
struct FakeStore {
    order: Arc<Mutex<Vec<String>>>,
    inserted: Arc<Mutex<Vec<StoredCalculation>>>,
    fail_with: Option<String>,
}

impl CalculationStore for FakeStore {
    fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError> {
        self.order.lock().unwrap().push("store".to_string());
        let stored = StoredCalculation {
            calculation_id: calc.calculation_id().to_string(),
            operand_a: calc.operand_a().to_canonical_string(),
            operator: operator_symbol(calc.operator()).to_string(),
            operand_b: calc.operand_b().to_canonical_string(),
            result: result.to_canonical_string(),
            created_at: CREATED_AT.to_string(),
        };
        self.inserted.lock().unwrap().push(stored.clone());
        match &self.fail_with {
            Some(message) => Err(StoreError::new(message.clone())),
            None => Ok(stored),
        }
    }
}

/// Fake-Publisher: protokolliert "publish_result" bzw. "publish_error" und
/// zeichnet die übergebenen Payloads auf.
struct FakePublisher {
    order: Arc<Mutex<Vec<String>>>,
    published: Arc<Mutex<Vec<PublishedResult>>>,
    errors: Arc<Mutex<Vec<(String, String)>>>,
    fail_with: Option<String>,
}

impl ResultPublisher for FakePublisher {
    fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError> {
        self.order.lock().unwrap().push("publish_result".to_string());
        self.published.lock().unwrap().push(entry.clone());
        match &self.fail_with {
            Some(message) => Err(PublishError::new(message.clone())),
            None => Ok(()),
        }
    }

    fn publish_error(&self, calculation_id: &str, detail: &str) -> Result<(), PublishError> {
        self.order.lock().unwrap().push("publish_error".to_string());
        self.errors
            .lock()
            .unwrap()
            .push((calculation_id.to_string(), detail.to_string()));
        Ok(())
    }
}

/// Baut einen Worker mit Fakes; optionale Fehlertexte schalten Store- bzw.
/// Publisher-Fehler ein. Das Reihenfolge-Protokoll teilen sich beide Fakes.
fn worker_with_fakes(
    store_fail: Option<&str>,
    publish_fail: Option<&str>,
    limits: WorkerLimits,
) -> (Worker, Arc<FakeStore>, Arc<FakePublisher>) {
    let order = Arc::new(Mutex::new(Vec::new()));
    let store = Arc::new(FakeStore {
        order: Arc::clone(&order),
        inserted: Arc::new(Mutex::new(Vec::new())),
        fail_with: store_fail.map(str::to_string),
    });
    let publisher = Arc::new(FakePublisher {
        order: Arc::clone(&order),
        published: Arc::new(Mutex::new(Vec::new())),
        errors: Arc::new(Mutex::new(Vec::new())),
        fail_with: publish_fail.map(str::to_string),
    });
    let worker = Worker::new(Arc::clone(&store), Arc::clone(&publisher), limits);
    (worker, store, publisher)
}

fn order_log(order: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    order.lock().unwrap().clone()
}

fn state_with_worker(worker: Worker) -> AppState {
    AppState {
        worker: Some(Arc::new(worker)),
        soap_endpoint: ENDPOINT.to_string(),
    }
}

// ---------------------------------------------------------------------
// domain::ValidatedCalculation
// ---------------------------------------------------------------------

/// Fall 1: Gültiger SOAP-Request (0.1 + 0.2) wird validiert übernommen;
/// `compute()` liefert kanonisch "0.3" (Festkomma, keine Endnullen).
#[test]
fn from_request_validates_and_computes_canonical_result() {
    let request = submit_request("0.1", "+", "0.2");
    let calc = validated_ok("gültiger Request 0.1 + 0.2", &request);

    assert_eq!(calc.calculation_id(), UUID);
    assert_eq!(calc.operand_a().to_canonical_string(), "0.1");
    assert_eq!(calc.operand_b().to_canonical_string(), "0.2");
    assert!(
        matches!(calc.operator(), Operator::Add),
        "Operator muss Add sein"
    );

    let result = compute_ok("0.1 + 0.2", &calc);
    assert_eq!(result.to_canonical_string(), "0.3");
}

/// Fall 2: Division durch Null wird schon in `from_request` mit wörtlicher
/// Meldung abgelehnt. Ergänzend: ungültige Operanden und Operatoren führen
/// die calc-core-Meldungen wörtlich weiter (kein stilles Fallback).
#[test]
fn from_request_rejects_division_by_zero_and_invalid_input_with_exact_messages() {
    validated_err(
        "Division durch Null",
        &submit_request("1", "/", "0"),
        DIVISION_BY_ZERO_MESSAGE,
    );
    validated_err(
        "ungültiger Operand",
        &submit_request("abc", "+", "0.2"),
        "Der Operand ist keine gültige Dezimalzahl.",
    );
    validated_err(
        "ungültiger Operator",
        &submit_request("0.1", "%", "0.2"),
        "Ungültiger Operator: erlaubt sind '+', '-', '*' und '/'.",
    );
}

// ---------------------------------------------------------------------
// worker::Worker — Reihenfolge und Payloads
// ---------------------------------------------------------------------

/// Fall 3: Erfolg — Reihenfolge exakt ["store", "publish_result"];
/// Store-Eingaben und PublishedResult stimmen Feld für Feld, der
/// Zeitstempel kommt aus dem Store, der traceparent wird durchgereicht
/// (auch als None).
#[test]
fn process_one_stores_first_then_publishes_with_store_timestamp_and_traceparent() {
    let (worker, store, publisher) = worker_with_fakes(None, None, WorkerLimits::default());

    let outcome = worker.process_one(valid_calculation(), Some(TRACEPARENT));
    assert!(outcome.is_ok(), "process_one hätte erfolgreich sein müssen");

    assert_eq!(
        order_log(&store.order),
        vec!["store".to_string(), "publish_result".to_string()],
        "Reihenfolge muss exakt store vor publish_result sein"
    );

    let expected_stored = StoredCalculation {
        calculation_id: UUID.to_string(),
        operand_a: "0.1".to_string(),
        operator: "+".to_string(),
        operand_b: "0.2".to_string(),
        result: "0.3".to_string(),
        created_at: CREATED_AT.to_string(),
    };
    assert_eq!(
        *store.inserted.lock().unwrap(),
        vec![expected_stored],
        "Store muss Eingaben und Ergebnis kanonisch erhalten"
    );

    let expected_published = PublishedResult {
        calculation_id: UUID.to_string(),
        operand_a: "0.1".to_string(),
        operator: "+".to_string(),
        operand_b: "0.2".to_string(),
        result: "0.3".to_string(),
        created_at: CREATED_AT.to_string(),
        traceparent: Some(TRACEPARENT.to_string()),
    };
    assert_eq!(
        *publisher.published.lock().unwrap(),
        vec![expected_published],
        "PublishedResult muss Ergebnis, Store-Zeitstempel und traceparent tragen"
    );
    assert!(publisher.errors.lock().unwrap().is_empty());

    // Ohne traceparent bleibt das Feld None; die übrigen Felder bleiben.
    let (worker, _store, publisher) = worker_with_fakes(None, None, WorkerLimits::default());
    let outcome = worker.process_one(valid_calculation(), None);
    assert!(outcome.is_ok(), "process_one ohne traceparent hätte erfolgreich sein müssen");
    let published = publisher.published.lock().unwrap();
    assert_eq!(published.len(), 1);
    assert_eq!(published[0].traceparent, None);
    assert_eq!(published[0].created_at, CREATED_AT);
    assert_eq!(published[0].result, "0.3");
}

/// Fall 4: Store-Fehler — Reihenfolge exakt ["store", "publish_error"],
/// der Store-Fehlertext wird als Detail an publish_error übergeben,
/// publish_result wird nie aufgerufen.
#[test]
fn process_one_store_failure_publishes_error_with_store_message() {
    const STORE_MESSAGE: &str = "Datenbank nicht erreichbar.";
    let (worker, store, publisher) =
        worker_with_fakes(Some(STORE_MESSAGE), None, WorkerLimits::default());

    let outcome = worker.process_one(valid_calculation(), Some(TRACEPARENT));
    assert!(outcome.is_err(), "Store-Fehler muss process_one fehlschlagen lassen");

    assert_eq!(
        order_log(&store.order),
        vec!["store".to_string(), "publish_error".to_string()],
        "Reihenfolge muss exakt store vor publish_error sein"
    );
    assert_eq!(
        *publisher.errors.lock().unwrap(),
        vec![(UUID.to_string(), STORE_MESSAGE.to_string())],
        "publish_error muss calculation_id und Store-Fehlertext erhalten"
    );
    assert!(
        publisher.published.lock().unwrap().is_empty(),
        "publish_result darf bei Store-Fehler nicht aufgerufen werden"
    );
}

/// Fall 5: Publisher-Fehler bei publish_result — process_one ist Err,
/// der Store wurde aufgerufen; kein publish_error und kein Retry
/// (SPECS §5: kein bestätigter Ergebnisweg bei Publikationsfehler).
#[test]
fn process_one_publisher_failure_is_an_error_after_store() {
    let (worker, store, publisher) =
        worker_with_fakes(None, Some("Redis nicht erreichbar."), WorkerLimits::default());

    let outcome = worker.process_one(valid_calculation(), Some(TRACEPARENT));
    assert!(
        outcome.is_err(),
        "Publisher-Fehler muss process_one fehlschlagen lassen"
    );

    assert_eq!(
        order_log(&store.order),
        vec!["store".to_string(), "publish_result".to_string()],
        "Store muss vor dem Publish-Versuch aufgerufen worden sein"
    );
    assert_eq!(store.inserted.lock().unwrap().len(), 1);
    assert!(
        publisher.errors.lock().unwrap().is_empty(),
        "bei Publisher-Fehler ist kein publish_error vorgesehen"
    );
}

/// Fall 6: Pending-Limit — Default ist (16, 128); bei max_pending 1 wird
/// das zweite Permit abgelehnt, nach Drop des ersten wieder erteilt;
/// `pending()` spiegelt die Reservierungen.
#[test]
fn try_reserve_enforces_pending_limit_and_permit_drop_releases_it() {
    let defaults = WorkerLimits::default();
    assert_eq!(defaults.max_concurrency, 16);
    assert_eq!(defaults.max_pending, 128);

    let (worker, _store, _publisher) = worker_with_fakes(
        None,
        None,
        WorkerLimits {
            max_concurrency: 1,
            max_pending: 1,
        },
    );
    assert_eq!(worker.pending(), 0);

    let first = match worker.try_reserve() {
        Ok(permit) => permit,
        Err(err) => panic!("erstes Permit hätte erteilt werden müssen: {err}"),
    };
    assert_eq!(worker.pending(), 1);

    match worker.try_reserve() {
        Ok(_) => panic!("zweites Permit hätte am Pending-Limit scheitern müssen"),
        Err(_) => {}
    }
    assert_eq!(worker.pending(), 1, "Abweisung darf den Pending-Zähler nicht verändern");

    drop(first);
    assert_eq!(worker.pending(), 0, "Permit-Drop muss den Platz freigeben");

    let _third = match worker.try_reserve() {
        Ok(permit) => permit,
        Err(err) => panic!("Permit nach Drop hätte wieder erteilt werden müssen: {err}"),
    };
    assert_eq!(worker.pending(), 1);
}

// ---------------------------------------------------------------------
// server — SOAP, WSDL, healthz
// ---------------------------------------------------------------------

/// Fall 7: Gültiger SOAP-Request → 202, text/xml, Body bestätigt die
/// calculation_id mit SubmitCalculationResponse und Status accepted.
#[test]
fn handle_soap_valid_request_returns_202_accepted() {
    let (worker, _store, _publisher) = worker_with_fakes(None, None, WorkerLimits::default());
    let state = state_with_worker(worker);

    let response = handle_soap(&state, valid_request_xml().as_bytes(), Some(TRACEPARENT));

    assert_eq!(response.status, 202);
    assert_eq!(response.content_type, "text/xml");
    assert!(
        response.body.contains(ENV_NS),
        "SOAP-Envelope-Namespace fehlt: {}",
        response.body
    );
    assert!(
        response.body.contains("SubmitCalculationResponse"),
        "SubmitCalculationResponse fehlt: {}",
        response.body
    );
    assert!(
        response.body.contains(UUID),
        "calculation_id fehlt: {}",
        response.body
    );
    assert!(
        response.body.contains("accepted"),
        "Status accepted fehlt: {}",
        response.body
    );
}

/// Fall 8: Nicht wohlgeformtes XML → 400 mit soapenv:Client und der
/// wörtlichen Abweisungsmeldung.
#[test]
fn handle_soap_malformed_xml_returns_400_client_fault() {
    let (worker, _store, _publisher) = worker_with_fakes(None, None, WorkerLimits::default());
    let state = state_with_worker(worker);
    let malformed = format!("<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"><soapenv:Body>");

    let response = handle_soap(&state, malformed.as_bytes(), None);

    assert_eq!(response.status, 400);
    assert!(
        response.body.contains("soapenv:Client"),
        "Faultcode soapenv:Client fehlt: {}",
        response.body
    );
    assert!(
        response.body.contains(SECURITY_MESSAGE),
        "Abweisungsmeldung fehlt: {}",
        response.body
    );
}

/// Fall 9: Division durch Null im SOAP-Request → 400; die fachliche
/// Meldung steht wörtlich im faultstring.
#[test]
fn handle_soap_division_by_zero_returns_400_with_verbatim_faultstring() {
    let (worker, _store, _publisher) = worker_with_fakes(None, None, WorkerLimits::default());
    let state = state_with_worker(worker);
    let xml = request_xml("1", "/", "0");

    let response = handle_soap(&state, xml.as_bytes(), None);

    assert_eq!(response.status, 400);
    assert!(
        response.body.contains("soapenv:Client"),
        "Faultcode soapenv:Client fehlt: {}",
        response.body
    );
    assert!(
        response
            .body
            .contains(&format!("<faultstring>{DIVISION_BY_ZERO_MESSAGE}</faultstring>")),
        "faultstring muss die Meldung wörtlich tragen: {}",
        response.body
    );
}

/// Fall 10: Erschöpftes Pending-Limit → 503 mit soapenv:Server und der
/// wörtlichen Auslastungsmeldung; der Request wird nicht angenommen.
#[test]
fn handle_soap_exhausted_pending_limit_returns_503_server_fault() {
    let (worker, store, _publisher) = worker_with_fakes(
        None,
        None,
        WorkerLimits {
            max_concurrency: 1,
            max_pending: 1,
        },
    );
    let state = state_with_worker(worker);

    // Ein gehaltener Permit belegt den einzigen Pending-Platz.
    let _held = match state.worker.as_ref().unwrap().try_reserve() {
        Ok(permit) => permit,
        Err(err) => panic!("Test-Permit hätte erteilt werden müssen: {err}"),
    };

    let response = handle_soap(&state, valid_request_xml().as_bytes(), Some(TRACEPARENT));

    assert_eq!(response.status, 503);
    assert!(
        response.body.contains("soapenv:Server"),
        "Faultcode soapenv:Server fehlt: {}",
        response.body
    );
    assert!(
        response.body.contains(BUSY_MESSAGE),
        "Auslastungsmeldung fehlt: {}",
        response.body
    );
    assert!(
        order_log(&store.order).is_empty(),
        "bei erschöpftem Pending-Limit darf nichts verarbeitet werden"
    );
}

/// Fall 11: Worker nicht initialisiert → 503 mit soapenv:Server und der
/// wörtlichen Meldung.
#[test]
fn handle_soap_without_worker_returns_503_server_fault() {
    let state = AppState {
        worker: None,
        soap_endpoint: ENDPOINT.to_string(),
    };

    let response = handle_soap(&state, valid_request_xml().as_bytes(), None);

    assert_eq!(response.status, 503);
    assert!(
        response.body.contains("soapenv:Server"),
        "Faultcode soapenv:Server fehlt: {}",
        response.body
    );
    assert!(
        response.body.contains(UNINITIALIZED_MESSAGE),
        "Meldung für nicht initialisierten Dienst fehlt: {}",
        response.body
    );
}

/// Fall 12: WSDL-Endpunkt → 200, text/xml, Body enthält die WSDL-Marker
/// und den konfigurierten Endpoint.
#[test]
fn handle_wsdl_returns_200_with_wsdl_markers() {
    let response = handle_wsdl(ENDPOINT);

    assert_eq!(response.status, 200);
    assert_eq!(response.content_type, "text/xml");
    for marker in [
        "wsdl:definitions",
        "CalculatorSoapService",
        CALC_NS,
        "elementFormDefault=\"qualified\"",
        "SubmitCalculationRequestMessage",
        "SubmitCalculationResponseMessage",
        "CalculatorSoapPortType",
        "CalculatorSoapBinding",
        ENDPOINT,
    ] {
        assert!(
            response.body.contains(marker),
            "WSDL-Marker fehlt: {marker}"
        );
    }
}

/// Fall 13: healthz → 200 mit exakt dem JSON-Body {"status":"ok"}.
#[test]
fn handle_healthz_returns_200_with_exact_ok_body() {
    let response = handle_healthz();

    assert_eq!(response.status, 200);
    assert_eq!(response.body, "{\"status\":\"ok\"}");
}
