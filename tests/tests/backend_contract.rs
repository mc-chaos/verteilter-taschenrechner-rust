//! TASK-16: Backend-Vertrag `calc_backend` (config, domain, ports, worker,
//! server) — async-Ausbau nach Orchestrator-Entscheidung.
//!
//! Roter Test gegen den verbindlichen Zielvertrag: die asynchronen Ports
//! (`#[async_trait]`), der Semaphore-begrenzte Worker mit `shutdown`, die
//! Stream-Feldverträge aus docs/SPECS.md §5, die Konfiguration aus §5 und
//! der echte axum-Router (§4/§11). Geprüft werden Input/Output und
//! Fehlerfälle an der Schnittstelle, die wörtlichen Meldungen aus
//! docs/SPECS.md §4/§5 und die Reihenfolge „erst Store, dann Publish“ (§5).
//!
//! Fakes sind deterministisch: `FakeStore`/`FakePublisher` protokollieren die
//! Aufrufreihenfolge in einem gemeinsamen `Mutex<Vec<String>>` und zeichnen
//! die übergebenen Payloads auf. Der Store liefert einen festen Zeitstempel
//! `CREATED_AT`, damit die Weiterreiche des Store-Zeitstempels in
//! `PublishedResult` prüfbar ist. Der Concurrency-Test nutzt tokio-Kanäle:
//! `GatedStore` blockiert jeden `insert` auf einem Release-Kanal und
//! protokolliert Start/Ende je Aufruf; daraus wird die Semaphore-Ordnung
//! bewiesen (zweiter Store-Start erst nach Freigabe des ersten).
//!
//! Prover-Entscheidungen, wo der Vertrag die Form offenlässt (dem Smith als
//! Implementierungsvorgabe gemeldet):
//! - `StoreError::new(String)` und `PublishError::new(String)` als
//!   Konstruktor mit Meldung; der Vertrag garantiert nur `Display`.
//! - `PublishedResult.traceparent` ist `Option<String>` (Eingabe ist
//!   `Option<&str>`); alle übrigen Felder sind `String`.
//! - Die Getter von `ValidatedCalculation` liefern Referenzen
//!   (`&str` bzw. `&Decimal`/`&Operator`).
//! - Antwort-`Content-Type` ist `text/xml` (SPECS §4: „Antworten: text/xml“);
//!   ein Charset-Zusatz wird toleriert.
//! - Stream-Felder: `traceparent` ist als Feld immer vorhanden; bei `None`
//!   ist der Wert der leere String. Die Fehler-Detailzeile ist fix
//!   „Berechnung fehlgeschlagen“ (SPECS §5); der rohe Store-Fehlertext
//!   verlässt den Worker nicht.
//! - Das Semaphore-Permit wird für die gesamte Dauer von `process_one`
//!   gehalten: bei `max_concurrency = 1` beginnt der zweite Store-Aufruf
//!   erst, nachdem der erste Auftrag vollständig (inkl. Publish) fertig ist.
//! - `Config`-Feldnamen und -typen werden über Typbindungen festgenagelt;
//!   Werte der URL-/Endpoint-Felder sind nicht geprüft (beliebig sinnvoll).
//!
//! Bewusst keine `unwrap`/`unwrap_err` auf `Result<_, ProcessError>`,
//! `Result<_, SubmitError>`, `Result<_, ConfigError>` oder
//! `Result<ValidatedCalculation, _>`: Der Vertrag garantiert für diese Typen
//! weder `Debug` noch `PartialEq`. Fehlertexte werden über `Display`
//! verglichen, nie verschluckt.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Request};
use axum::response::Response;
use calc_backend::config::Config;
use calc_backend::domain::ValidatedCalculation;
use calc_backend::ports::{
    error_stream_fields, result_stream_fields, CalculationStore, PublishError, PublishedResult,
    ResultPublisher, StoreError, StoredCalculation,
};
use calc_backend::server::{handle_healthz, handle_soap, handle_wsdl, router, AppState};
use calc_backend::worker::{Worker, WorkerLimits};
use calc_core::soap::SubmitCalculationRequest;
use calc_core::{Decimal, Operator};
use http_body_util::BodyExt;
use tokio::sync::{mpsc, Mutex as TokioMutex};
use tower::ServiceExt;

const ENV_NS: &str = "http://schemas.xmlsoap.org/soap/envelope/";
const CALC_NS: &str = "urn:verteilter-taschenrechner:soap:v1";
const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";
const TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
const CREATED_AT: &str = "2026-12-06T12:00:00Z";
const ENDPOINT: &str = "http://backend:8001/ws/calculator";

const SECURITY_MESSAGE: &str =
    "SOAP-Envelope ist nicht wohlgeformt oder wurde aus Sicherheitsgründen abgewiesen.";
const DIVISION_BY_ZERO_MESSAGE: &str = "Null ist als Divisor nicht erlaubt.";
const BUSY_MESSAGE: &str = "Der Berechnungsdienst ist ausgelastet; bitte später erneut versuchen.";
const UNINITIALIZED_MESSAGE: &str = "Der Berechnungsdienst ist nicht initialisiert.";
const ERROR_DETAIL: &str = "Berechnung fehlgeschlagen";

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

/// Kanonischer Store-Datensatz aus Eingabe und Ergebnis, fester Zeitstempel.
fn stored_from(calc: &ValidatedCalculation, result: &Decimal) -> StoredCalculation {
    StoredCalculation {
        calculation_id: calc.calculation_id().to_string(),
        operand_a: calc.operand_a().to_canonical_string(),
        operator: operator_symbol(calc.operator()).to_string(),
        operand_b: calc.operand_b().to_canonical_string(),
        result: result.to_canonical_string(),
        created_at: CREATED_AT.to_string(),
    }
}

/// Erwartete Stream-Feldliste als `Vec<(String, String)>`.
fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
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

#[async_trait]
impl CalculationStore for FakeStore {
    async fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError> {
        self.order.lock().unwrap().push("store".to_string());
        let stored = stored_from(calc, result);
        self.inserted.lock().unwrap().push(stored.clone());
        match &self.fail_with {
            Some(message) => Err(StoreError::new(message.clone())),
            None => Ok(stored),
        }
    }
}

/// Fake-Publisher: protokolliert "publish_result" bzw. "publish_error" und
/// zeichnet die übergebenen Payloads auf. `publish_error` erhält nur
/// `calculation_id` und `traceparent` — keinen freien Detailtext.
struct FakePublisher {
    order: Arc<Mutex<Vec<String>>>,
    published: Arc<Mutex<Vec<PublishedResult>>>,
    errors: Arc<Mutex<Vec<(String, Option<String>)>>>,
    fail_with: Option<String>,
}

#[async_trait]
impl ResultPublisher for FakePublisher {
    async fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError> {
        self.order
            .lock()
            .unwrap()
            .push("publish_result".to_string());
        self.published.lock().unwrap().push(entry.clone());
        match &self.fail_with {
            Some(message) => Err(PublishError::new(message.clone())),
            None => Ok(()),
        }
    }

    async fn publish_error(
        &self,
        calculation_id: &str,
        traceparent: Option<&str>,
    ) -> Result<(), PublishError> {
        self.order.lock().unwrap().push("publish_error".to_string());
        self.errors
            .lock()
            .unwrap()
            .push((calculation_id.to_string(), traceparent.map(str::to_string)));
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

/// Router mit frischem Worker und Fakes für die HTTP-Vertragstests.
fn router_with_worker() -> axum::Router {
    let (worker, _store, _publisher) = worker_with_fakes(None, None, WorkerLimits::default());
    router(state_with_worker(worker))
}

/// Antwort-Body als UTF-8-String.
async fn body_string(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

// ---------------------------------------------------------------------
// Concurrency-Fakes: kanal-gesteuerter Store und Ereignis-Publisher
// ---------------------------------------------------------------------

/// Store, der jeden `insert` auf einem Release-Kanal blockiert. Jeder Aufruf
/// meldet `store:<n>:start` vor der Blockade und `store:<n>:end` nach der
/// Freigabe über den Ereigniskanal. Damit ist beweisbar, wann ein Aufruf
/// beginnt und wann er endet — unabhängig von Scheduler-Timing.
struct GatedStore {
    calls: AtomicUsize,
    events: mpsc::UnboundedSender<String>,
    releases: TokioMutex<mpsc::Receiver<()>>,
}

#[async_trait]
impl CalculationStore for GatedStore {
    async fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        let _ = self.events.send(format!("store:{call}:start"));
        {
            let mut releases = self.releases.lock().await;
            let release = releases.recv().await;
            assert!(
                release.is_some(),
                "Release-Kanal geschlossen, bevor insert freigegeben wurde"
            );
        }
        let _ = self.events.send(format!("store:{call}:end"));
        Ok(stored_from(calc, result))
    }
}

/// Publisher, der jedes Ereignis in den gemeinsamen Kanal meldet.
struct EventPublisher {
    events: mpsc::UnboundedSender<String>,
}

#[async_trait]
impl ResultPublisher for EventPublisher {
    async fn publish_result(&self, _entry: &PublishedResult) -> Result<(), PublishError> {
        let _ = self.events.send("publish_result".to_string());
        Ok(())
    }

    async fn publish_error(
        &self,
        _calculation_id: &str,
        _traceparent: Option<&str>,
    ) -> Result<(), PublishError> {
        let _ = self.events.send("publish_error".to_string());
        Ok(())
    }
}

/// Nächstes Ereignis mit Timeout; jedes erwartete Ereignis muss exakt
/// eintreffen, sonst schlägt der Test fehl statt zu hängen.
async fn recv_event(rx: &mut mpsc::UnboundedReceiver<String>, expected: &str) -> String {
    match tokio::time::timeout(Duration::from_secs(5), rx.recv()).await {
        Ok(Some(event)) => {
            assert_eq!(event, expected, "unerwartetes Ereignis im Ablaufprotokoll");
            event
        }
        Ok(None) => panic!("Ereigniskanal geschlossen, erwartet: {expected}"),
        Err(_) => panic!("Timeout: erwartetes Ereignis {expected} blieb aus"),
    }
}

// ---------------------------------------------------------------------
// domain::ValidatedCalculation
// ---------------------------------------------------------------------

/// Gültiger SOAP-Request (0.1 + 0.2) wird validiert übernommen;
/// `compute()` liefert kanonisch "0.3" (Festkomma, keine Endnullen).
#[tokio::test]
async fn from_request_validates_and_computes_canonical_result() {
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

/// Division durch Null wird schon in `from_request` mit wörtlicher Meldung
/// abgelehnt. Ungültige Operanden und Operatoren führen die calc-core-
/// Meldungen wörtlich weiter (kein stilles Fallback).
#[tokio::test]
async fn from_request_rejects_division_by_zero_and_invalid_input_with_exact_messages() {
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
// config::Config — Defaults, Overrides, ungültige Werte
// ---------------------------------------------------------------------

/// Leere Map → Defaults 16/128 und Ok; exakte Env-Namen als Schlüssel →
/// Overrides; ungültige Zahlwerte → Err. Die übrigen Felder werden nur als
/// `String`-Feldern festgenagelt, ihre Werte sind nicht geprüft.
#[tokio::test]
async fn config_from_map_defaults_overrides_and_invalid_values() {
    let empty: HashMap<String, String> = HashMap::new();
    let defaults = match Config::from_map(&empty) {
        Ok(config) => config,
        Err(_) => panic!("leere Map hätte eine gültige Default-Konfiguration liefern müssen"),
    };
    assert_eq!(defaults.worker_max_concurrency, 16);
    assert_eq!(defaults.worker_max_pending, 128);
    let (_database_url, _redis_url, _soap_endpoint, _bind_addr): (
        &String,
        &String,
        &String,
        &String,
    ) = (
        &defaults.database_url,
        &defaults.redis_url,
        &defaults.soap_endpoint,
        &defaults.bind_addr,
    );

    let mut overrides: HashMap<String, String> = HashMap::new();
    overrides.insert("WORKER_MAX_CONCURRENCY".to_string(), "4".to_string());
    overrides.insert("WORKER_MAX_PENDING".to_string(), "8".to_string());
    let overridden = match Config::from_map(&overrides) {
        Ok(config) => config,
        Err(_) => panic!("gültige Overrides hätten übernommen werden müssen"),
    };
    assert_eq!(overridden.worker_max_concurrency, 4);
    assert_eq!(overridden.worker_max_pending, 8);

    let mut invalid_concurrency: HashMap<String, String> = HashMap::new();
    invalid_concurrency.insert("WORKER_MAX_CONCURRENCY".to_string(), "abc".to_string());
    assert!(
        Config::from_map(&invalid_concurrency).is_err(),
        "WORKER_MAX_CONCURRENCY=abc hätte abgelehnt werden müssen"
    );

    let mut invalid_pending: HashMap<String, String> = HashMap::new();
    invalid_pending.insert("WORKER_MAX_PENDING".to_string(), "abc".to_string());
    assert!(
        Config::from_map(&invalid_pending).is_err(),
        "WORKER_MAX_PENDING=abc hätte abgelehnt werden müssen"
    );
}

/// Ohne `OIDC_JWKS_URL` zeigt der Default auf den Rauthy-Certs-Endpunkt
/// `/auth/v1/oidc/certs` statt auf einen geratenen Well-Known-Pfad.
/// TASK-91: Der Issuer-Default traegt den WebUI-Port 8140 (Block 8140-8149).
#[test]
fn config_default_jwks_url_uses_oidc_certs_path() {
    let empty: HashMap<String, String> = HashMap::new();
    let config = Config::from_map(&empty).expect("leere Map liefert Defaults");
    assert_eq!(config.oidc_issuer, "https://localhost:8140/auth/v1/");
    assert_eq!(
        config.oidc_jwks_url,
        "https://localhost:8140/auth/v1/oidc/certs"
    );
}

/// `from_env` liest exakt `WORKER_MAX_CONCURRENCY`, `WORKER_MAX_PENDING` und
/// `redis_url`. Der Test kontrolliert seine Voraussetzungen selbst: Er
/// entfernt die Variablen, setzt sie explizit und räumt am Ende auf. Kein
/// anderer Test liest diese Variablen. Die Env-Mutationen liegen bewusst in
/// einem Test, weil die Prozessumgebung zwischen parallelen Tests geteilt ist.
#[tokio::test]
async fn config_from_env_reads_exact_variable_names_and_rejects_invalid_numbers() {
    const CONCURRENCY: &str = "WORKER_MAX_CONCURRENCY";
    const PENDING: &str = "WORKER_MAX_PENDING";
    const REDIS_URL: &str = "redis_url";
    std::env::remove_var(CONCURRENCY);
    std::env::remove_var(PENDING);
    std::env::remove_var(REDIS_URL);

    let defaults = match Config::from_env() {
        Ok(config) => config,
        Err(_) => panic!("from_env ohne gesetzte Variablen hätte Defaults liefern müssen"),
    };
    assert_eq!(defaults.worker_max_concurrency, 16);
    assert_eq!(defaults.worker_max_pending, 128);
    assert_eq!(
        defaults.redis_url, "redis://mq:6379",
        "ohne redis_url gilt der Default ohne Passwort"
    );

    std::env::set_var(CONCURRENCY, "4");
    std::env::set_var(PENDING, "8");
    std::env::set_var(REDIS_URL, "redis://mq:6379/1?password=dummy");
    let overridden = match Config::from_env() {
        Ok(config) => config,
        Err(_) => panic!("from_env hätte die gesetzten Overrides übernehmen müssen"),
    };
    assert_eq!(overridden.worker_max_concurrency, 4);
    assert_eq!(overridden.worker_max_pending, 8);
    assert_eq!(
        overridden.redis_url, "redis://mq:6379/1?password=dummy",
        "from_env muss redis_url aus der Umgebung lesen"
    );

    std::env::set_var(CONCURRENCY, "abc");
    assert!(
        Config::from_env().is_err(),
        "from_env mit WORKER_MAX_CONCURRENCY=abc hätte ablehnen müssen"
    );

    std::env::remove_var(CONCURRENCY);
    std::env::remove_var(PENDING);
    std::env::remove_var(REDIS_URL);
}

// ---------------------------------------------------------------------
// worker::Worker — Reihenfolge und Payloads
// ---------------------------------------------------------------------

/// Erfolg — Reihenfolge exakt ["store", "publish_result"]; Store-Eingaben
/// und PublishedResult stimmen Feld für Feld, der Zeitstempel kommt aus dem
/// Store, der traceparent wird durchgereicht (auch als None).
#[tokio::test]
async fn process_one_stores_first_then_publishes_with_store_timestamp_and_traceparent() {
    let (worker, store, publisher) = worker_with_fakes(None, None, WorkerLimits::default());

    let outcome = worker
        .process_one(valid_calculation(), Some(TRACEPARENT))
        .await;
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
    let outcome = worker.process_one(valid_calculation(), None).await;
    assert!(
        outcome.is_ok(),
        "process_one ohne traceparent hätte erfolgreich sein müssen"
    );
    let published = publisher.published.lock().unwrap();
    assert_eq!(published.len(), 1);
    assert_eq!(published[0].traceparent, None);
    assert_eq!(published[0].created_at, CREATED_AT);
    assert_eq!(published[0].result, "0.3");
}

/// Store-Fehler — Reihenfolge exakt ["store", "publish_error"]; der
/// Fake-Publisher erhält calculation_id und traceparent, aber NICHT den
/// rohen Store-Fehlertext (das Fehler-Detail ist fix, siehe
/// `error_stream_fields`). publish_result wird nie aufgerufen.
#[tokio::test]
async fn process_one_store_failure_publishes_error_without_raw_store_message() {
    const STORE_MESSAGE: &str = "Datenbank nicht erreichbar.";
    let (worker, store, publisher) =
        worker_with_fakes(Some(STORE_MESSAGE), None, WorkerLimits::default());

    let outcome = worker
        .process_one(valid_calculation(), Some(TRACEPARENT))
        .await;
    assert!(
        outcome.is_err(),
        "Store-Fehler muss process_one fehlschlagen lassen"
    );

    assert_eq!(
        order_log(&store.order),
        vec!["store".to_string(), "publish_error".to_string()],
        "Reihenfolge muss exakt store vor publish_error sein"
    );
    assert_eq!(
        *publisher.errors.lock().unwrap(),
        vec![(UUID.to_string(), Some(TRACEPARENT.to_string()))],
        "publish_error muss genau calculation_id und traceparent erhalten"
    );
    for (calculation_id, traceparent) in publisher.errors.lock().unwrap().iter() {
        assert_ne!(
            calculation_id, STORE_MESSAGE,
            "roher Store-Fehlertext darf nicht als calculation_id durchschlüpfen"
        );
        assert_ne!(
            traceparent.as_deref(),
            Some(STORE_MESSAGE),
            "roher Store-Fehlertext darf nicht als traceparent durchschlüpfen"
        );
    }
    assert!(
        publisher.published.lock().unwrap().is_empty(),
        "publish_result darf bei Store-Fehler nicht aufgerufen werden"
    );

    // Ohne traceparent reicht publish_error None durch.
    let (worker, _store, publisher) =
        worker_with_fakes(Some(STORE_MESSAGE), None, WorkerLimits::default());
    let outcome = worker.process_one(valid_calculation(), None).await;
    assert!(
        outcome.is_err(),
        "Store-Fehler muss process_one fehlschlagen lassen"
    );
    assert_eq!(
        *publisher.errors.lock().unwrap(),
        vec![(UUID.to_string(), None)],
        "publish_error ohne traceparent muss None durchreichen"
    );
}

/// Publisher-Fehler bei publish_result — process_one ist Err, der Store
/// wurde aufgerufen; kein publish_error und kein Retry (SPECS §5: kein
/// bestätigter Ergebnisweg bei Publikationsfehler).
#[tokio::test]
async fn process_one_publisher_failure_is_an_error_after_store() {
    let (worker, store, publisher) = worker_with_fakes(
        None,
        Some("Redis nicht erreichbar."),
        WorkerLimits::default(),
    );

    let outcome = worker
        .process_one(valid_calculation(), Some(TRACEPARENT))
        .await;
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

/// Concurrency — bei max_concurrency 1 beginnt der zweite Store-Aufruf
/// erst, nachdem der erste freigegeben und vollständig abgeschlossen wurde.
/// Beweis über das Ereignisprotokoll: (a) solange der erste insert blockiert,
/// erscheint kein zweites Start-Ereignis; (b) das nächste Ereignis nach der
/// Freigabe ist das Ende des ersten insert, nicht der Start des zweiten;
/// (c) die Gesamtreihenfolge ist exakt festgelegt. `shutdown` wartet auf den
/// noch laufenden zweiten Auftrag und kehrt erst zurück, wenn beide Tasks
/// beendet sind.
#[tokio::test(flavor = "multi_thread")]
async fn process_one_concurrency_is_serialized_by_semaphore_and_shutdown_waits() {
    let (events_tx, mut events_rx) = mpsc::unbounded_channel::<String>();
    let (release_tx, release_rx) = mpsc::channel::<()>(2);
    let store = Arc::new(GatedStore {
        calls: AtomicUsize::new(0),
        events: events_tx.clone(),
        releases: TokioMutex::new(release_rx),
    });
    let publisher = Arc::new(EventPublisher {
        events: events_tx.clone(),
    });
    drop(events_tx);
    let worker = Arc::new(Worker::new(
        store,
        publisher,
        WorkerLimits {
            max_concurrency: 1,
            max_pending: 4,
        },
    ));

    let mut seen: Vec<String> = Vec::new();

    let worker_a = Arc::clone(&worker);
    let task_a = tokio::spawn(async move {
        worker_a
            .process_one(valid_calculation(), Some(TRACEPARENT))
            .await
    });

    // Der erste Auftrag hat das Permit und blockiert im insert.
    seen.push(recv_event(&mut events_rx, "store:1:start").await);

    let worker_b = Arc::clone(&worker);
    let task_b = tokio::spawn(async move {
        worker_b
            .process_one(valid_calculation(), Some(TRACEPARENT))
            .await
    });

    // Solange der erste insert blockiert, darf kein zweiter Store beginnen.
    match tokio::time::timeout(Duration::from_millis(300), events_rx.recv()).await {
        Err(_) => {} // Timeout: kein Ereignis — korrekt bei einem Permit.
        Ok(Some(event)) => panic!("zweiter Store-Aufruf begann zu früh: {event}"),
        Ok(None) => panic!("Ereigniskanal wurde unerwartet geschlossen"),
    }

    // Freigabe des ersten insert. Das nächste Ereignis muss das Ende des
    // ersten insert sein — wäre der zweite Auftrag ohne Semaphore schon
    // gestartet, läge sein Start-Ereignis hier zuerst im Kanal.
    release_tx.send(()).await.unwrap();
    seen.push(recv_event(&mut events_rx, "store:1:end").await);
    seen.push(recv_event(&mut events_rx, "publish_result").await);
    seen.push(recv_event(&mut events_rx, "store:2:start").await);

    // Der zweite Auftrag blockiert jetzt im insert. shutdown darf nicht
    // zurückkehren, solange er läuft.
    let worker_shutdown = Arc::clone(&worker);
    let mut shutdown_task = tokio::spawn(async move { worker_shutdown.shutdown().await });
    tokio::time::sleep(Duration::from_millis(50)).await;
    match tokio::time::timeout(Duration::from_millis(300), &mut shutdown_task).await {
        Err(_) => {} // shutdown wartet noch — korrekt.
        Ok(join) => {
            join.unwrap();
            panic!("shutdown kehrte zurück, obwohl der zweite Auftrag noch läuft");
        }
    }

    // Freigabe des zweiten insert; shutdown schließt ab, beide Tasks sind
    // beendet, ohne dass sie vorher einzeln abgewartet wurden.
    release_tx.send(()).await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), &mut shutdown_task)
        .await
        .expect("shutdown hätte nach der Freigabe abschließen müssen")
        .unwrap();
    assert!(
        task_a.is_finished(),
        "Task A muss nach shutdown beendet sein"
    );
    assert!(
        task_b.is_finished(),
        "Task B muss nach shutdown beendet sein"
    );

    let outcome_a = tokio::time::timeout(Duration::from_secs(5), task_a)
        .await
        .expect("Task A hätte nach shutdown bereits beendet sein müssen")
        .unwrap();
    assert!(
        outcome_a.is_ok(),
        "erster Auftrag hätte erfolgreich sein müssen"
    );
    let outcome_b = tokio::time::timeout(Duration::from_secs(5), task_b)
        .await
        .expect("Task B hätte nach shutdown bereits beendet sein müssen")
        .unwrap();
    assert!(
        outcome_b.is_ok(),
        "zweiter Auftrag hätte erfolgreich sein müssen"
    );

    while let Ok(event) = events_rx.try_recv() {
        seen.push(event);
    }
    assert_eq!(
        seen,
        vec![
            "store:1:start".to_string(),
            "store:1:end".to_string(),
            "publish_result".to_string(),
            "store:2:start".to_string(),
            "store:2:end".to_string(),
            "publish_result".to_string(),
        ],
        "Gesamtreihenfolge muss die Semaphore-Serialisierung beweisen"
    );
}

/// Pending-Limit — Default ist (16, 128); bei max_pending 1 wird das zweite
/// Permit abgelehnt, nach Drop des ersten wieder erteilt; `pending()`
/// spiegelt die Reservierungen.
#[tokio::test]
async fn try_reserve_enforces_pending_limit_and_permit_drop_releases_it() {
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
    assert_eq!(
        worker.pending(),
        1,
        "Abweisung darf den Pending-Zähler nicht verändern"
    );

    drop(first);
    assert_eq!(worker.pending(), 0, "Permit-Drop muss den Platz freigeben");

    let _third = match worker.try_reserve() {
        Ok(permit) => permit,
        Err(err) => panic!("Permit nach Drop hätte wieder erteilt werden müssen: {err}"),
    };
    assert_eq!(worker.pending(), 1);
}

// ---------------------------------------------------------------------
// server — synchrone Kerne: SOAP, WSDL, healthz
// ---------------------------------------------------------------------

/// Gültiger SOAP-Request → 202, text/xml, Body bestätigt die
/// calculation_id mit SubmitCalculationResponse und Status accepted.
#[tokio::test]
async fn handle_soap_valid_request_returns_202_accepted() {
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

/// Nicht wohlgeformtes XML → 400 mit soapenv:Client und der wörtlichen
/// Abweisungsmeldung.
#[tokio::test]
async fn handle_soap_malformed_xml_returns_400_client_fault() {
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

/// Division durch Null im SOAP-Request → 400; die fachliche Meldung steht
/// wörtlich im faultstring.
#[tokio::test]
async fn handle_soap_division_by_zero_returns_400_with_verbatim_faultstring() {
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
        response.body.contains(&format!(
            "<faultstring>{DIVISION_BY_ZERO_MESSAGE}</faultstring>"
        )),
        "faultstring muss die Meldung wörtlich tragen: {}",
        response.body
    );
}

/// Erschöpftes Pending-Limit → 503 mit soapenv:Server und der wörtlichen
/// Auslastungsmeldung; der Request wird nicht angenommen.
#[tokio::test]
async fn handle_soap_exhausted_pending_limit_returns_503_server_fault() {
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

/// Worker nicht initialisiert → 503 mit soapenv:Server und der wörtlichen
/// Meldung.
#[tokio::test]
async fn handle_soap_without_worker_returns_503_server_fault() {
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

/// WSDL-Endpunkt → 200, text/xml, Body enthält die WSDL-Marker und den
/// konfigurierten Endpoint.
#[tokio::test]
async fn handle_wsdl_returns_200_with_wsdl_markers() {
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

/// healthz → 200 mit exakt dem JSON-Body {"status":"ok"}.
#[tokio::test]
async fn handle_healthz_returns_200_with_exact_ok_body() {
    let response = handle_healthz();

    assert_eq!(response.status, 200);
    assert_eq!(response.body, "{\"status\":\"ok\"}");
}

// ---------------------------------------------------------------------
// server::router — echter axum-Router (oneshot)
// ---------------------------------------------------------------------

/// POST /ws/calculator mit gültigem SOAP-Body → 202; Body bestätigt die
/// calculation_id mit SubmitCalculationResponse und Status accepted.
#[tokio::test(flavor = "multi_thread")]
async fn router_post_soap_returns_202_accepted() {
    let request = Request::builder()
        .method("POST")
        .uri("/ws/calculator")
        .header(header::CONTENT_TYPE, "text/xml; charset=utf-8")
        .body(Body::from(valid_request_xml()))
        .unwrap();

    let response = router_with_worker().oneshot(request).await.unwrap();

    assert_eq!(response.status().as_u16(), 202);
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .expect("Content-Type-Header fehlt")
        .to_str()
        .unwrap();
    assert!(
        content_type.starts_with("text/xml"),
        "Content-Type muss text/xml sein, war: {content_type}"
    );
    let body = body_string(response).await;
    assert!(
        body.contains(ENV_NS),
        "SOAP-Envelope-Namespace fehlt: {body}"
    );
    assert!(
        body.contains("SubmitCalculationResponse"),
        "SubmitCalculationResponse fehlt: {body}"
    );
    assert!(body.contains(UUID), "calculation_id fehlt: {body}");
    assert!(body.contains("accepted"), "Status accepted fehlt: {body}");
}

/// GET /ws/calculator.wsdl → 200 mit WSDL-Markern und konfiguriertem
/// Endpoint.
#[tokio::test(flavor = "multi_thread")]
async fn router_wsdl_returns_200_with_wsdl_markers() {
    let request = Request::builder()
        .method("GET")
        .uri("/ws/calculator.wsdl")
        .body(Body::empty())
        .unwrap();

    let response = router_with_worker().oneshot(request).await.unwrap();

    assert_eq!(response.status().as_u16(), 200);
    let body = body_string(response).await;
    for marker in [
        "wsdl:definitions",
        "CalculatorSoapService",
        CALC_NS,
        ENDPOINT,
    ] {
        assert!(body.contains(marker), "WSDL-Marker fehlt: {marker}");
    }
}

/// GET /healthz → 200 mit exakt dem JSON-Body {"status":"ok"}.
#[tokio::test(flavor = "multi_thread")]
async fn router_healthz_returns_200_with_exact_ok_body() {
    let request = Request::builder()
        .method("GET")
        .uri("/healthz")
        .body(Body::empty())
        .unwrap();

    let response = router_with_worker().oneshot(request).await.unwrap();

    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(body_string(response).await, "{\"status\":\"ok\"}");
}

/// Unbekannter Pfad → 404.
#[tokio::test(flavor = "multi_thread")]
async fn router_unknown_path_returns_404() {
    let request = Request::builder()
        .method("GET")
        .uri("/unbekannt")
        .body(Body::empty())
        .unwrap();

    let response = router_with_worker().oneshot(request).await.unwrap();

    assert_eq!(response.status().as_u16(), 404);
}

// ---------------------------------------------------------------------
// ports — Stream-Feldverträge (SPECS §5, exakte Reihenfolge und Werte)
// ---------------------------------------------------------------------

/// Erfolgsfelder: status=ok, calculation_id, operand_a, operator,
/// operand_b, result, created_at, traceparent — exakt diese Reihenfolge.
/// Ohne traceparent ist das Feld leer, bleibt aber vorhanden.
#[tokio::test]
async fn result_stream_fields_have_exact_order_and_values() {
    let entry = PublishedResult {
        calculation_id: UUID.to_string(),
        operand_a: "0.1".to_string(),
        operator: "+".to_string(),
        operand_b: "0.2".to_string(),
        result: "0.3".to_string(),
        created_at: CREATED_AT.to_string(),
        traceparent: Some(TRACEPARENT.to_string()),
    };
    assert_eq!(
        result_stream_fields(&entry),
        fields(&[
            ("status", "ok"),
            ("calculation_id", UUID),
            ("operand_a", "0.1"),
            ("operator", "+"),
            ("operand_b", "0.2"),
            ("result", "0.3"),
            ("created_at", CREATED_AT),
            ("traceparent", TRACEPARENT),
        ]),
        "Erfolgsfelder müssen exakt der SPECS-§5-Reihenfolge entsprechen"
    );

    let without_traceparent = PublishedResult {
        traceparent: None,
        ..entry.clone()
    };
    assert_eq!(
        result_stream_fields(&without_traceparent),
        fields(&[
            ("status", "ok"),
            ("calculation_id", UUID),
            ("operand_a", "0.1"),
            ("operator", "+"),
            ("operand_b", "0.2"),
            ("result", "0.3"),
            ("created_at", CREATED_AT),
            ("traceparent", ""),
        ]),
        "ohne traceparent muss das Feld leer bleiben"
    );
}

/// Fehlerfelder: status=error, error_code=INTERNAL_ERROR,
/// detail=Berechnung fehlgeschlagen, traceparent — exakt diese Reihenfolge,
/// fixes Detail, kein roher Fehlertext. Ohne traceparent ist das Feld leer.
#[tokio::test]
async fn error_stream_fields_have_exact_order_and_values() {
    assert_eq!(
        error_stream_fields(UUID, Some(TRACEPARENT)),
        fields(&[
            ("status", "error"),
            ("error_code", "INTERNAL_ERROR"),
            ("detail", ERROR_DETAIL),
            ("traceparent", TRACEPARENT),
        ]),
        "Fehlerfelder müssen exakt der SPECS-§5-Reihenfolge entsprechen"
    );
    assert_eq!(
        error_stream_fields(UUID, None),
        fields(&[
            ("status", "error"),
            ("error_code", "INTERNAL_ERROR"),
            ("detail", ERROR_DETAIL),
            ("traceparent", ""),
        ]),
        "ohne traceparent muss das Feld leer bleiben"
    );
}

// ---------------------------------------------------------------------
// Devil-Gate: SOAP-Body-Limit am echten axum-Router (SPECS §4)
// ---------------------------------------------------------------------

const SOAP_SIZE_MESSAGE: &str =
    "Der SOAP-Request überschreitet das erlaubte Größenlimit von 64 KiB.";

/// Baut einen sonst gültigen SOAP-Request mit exakt `total_len` Bytes: Ein
/// Kommentar vor dem Envelope-Ende füllt auf. Alle Zeichen sind ASCII.
fn soap_body_with_exact_len(total_len: usize) -> Vec<u8> {
    let base = valid_request_xml();
    let overhead = "<!---->".len();
    assert!(
        total_len >= base.len() + overhead,
        "Ziellänge {total_len} ist kleiner als der Basis-Request ({})",
        base.len()
    );
    let filler = "x".repeat(total_len - base.len() - overhead);
    let xml = base.replace(
        "</soapenv:Envelope>",
        &format!("<!--{filler}--></soapenv:Envelope>"),
    );
    assert_eq!(xml.len(), total_len, "Konstruktionsfehler: Byte-Länge");
    xml.into_bytes()
}

/// Liest den Inhalt eines einfachen XML-Elements (z. B. `faultstring`) exakt.
fn element_text<'a>(body: &'a str, name: &str) -> &'a str {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let start = body
        .find(&open)
        .unwrap_or_else(|| panic!("<{name}> fehlt: {body}"))
        + open.len();
    let end = body[start..]
        .find(&close)
        .unwrap_or_else(|| panic!("</{name}> fehlt: {body}"))
        + start;
    &body[start..end]
}

/// POST /ws/calculator mit einem Body über 64 KiB → 400 mit dem wörtlichen
/// Client-Fault aus SPECS §4 (Zeile 261), nicht der Framework-Fehler.
#[tokio::test(flavor = "multi_thread")]
async fn router_soap_body_over_64_kib_returns_client_fault() {
    let request = Request::builder()
        .method("POST")
        .uri("/ws/calculator")
        .header(header::CONTENT_TYPE, "text/xml; charset=utf-8")
        .body(Body::from(soap_body_with_exact_len(65537)))
        .unwrap();

    let response = router_with_worker().oneshot(request).await.unwrap();

    assert_eq!(
        response.status().as_u16(),
        400,
        "Body über 64 KiB muss den spezifizierten Client-Fault liefern"
    );
    let body = body_string(response).await;
    assert_eq!(element_text(&body, "faultcode"), "soapenv:Client");
    assert_eq!(element_text(&body, "faultstring"), SOAP_SIZE_MESSAGE);
}

/// POST /ws/calculator mit einem Body über dem axum-Default (2 MiB + 1) →
/// ebenfalls 400 mit dem wörtlichen Client-Fault aus SPECS §4. Das
/// Größenlimit des Domänenkerns gilt für jeden Body über 64 KiB; ein
/// Framework-413 wäre ein stiller Fallback auf ein fremdes Limit.
#[tokio::test(flavor = "multi_thread")]
async fn router_soap_body_above_axum_default_returns_client_fault() {
    let request = Request::builder()
        .method("POST")
        .uri("/ws/calculator")
        .header(header::CONTENT_TYPE, "text/xml; charset=utf-8")
        .body(Body::from(soap_body_with_exact_len(2 * 1024 * 1024 + 1)))
        .unwrap();

    let response = router_with_worker().oneshot(request).await.unwrap();

    assert_eq!(
        response.status().as_u16(),
        400,
        "Body über dem axum-Default muss den spezifizierten Client-Fault liefern"
    );
    let body = body_string(response).await;
    assert_eq!(element_text(&body, "faultcode"), "soapenv:Client");
    assert_eq!(element_text(&body, "faultstring"), SOAP_SIZE_MESSAGE);
}
