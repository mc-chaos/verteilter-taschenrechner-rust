//! TASK-17: Frontend-Vertrag `calc_frontend` (config, ports, api,
//! soap_client, redis_reader, db_reader, otel) — REST-API, SOAP-Client,
//! Redis-XREAD, PostgreSQL-Verlauf, Health und OTLP-Gateway.
//!
//! Roter Test gegen den verbindlichen Zielvertrag aus docs/SPECS.md §3
//! (HTTP-Verträge, Feldreihenfolgen, Statuscodes, wörtliche Meldungen),
//! §4 (SOAPAction, Timeouts), §5 (XREAD-Kommando, Stream-Ereignisse) und
//! §11 (Modulschnitt). Alle externen Grenzen (SOAP, Redis, PostgreSQL,
//! Collector) werden durch deterministische Fakes ersetzt; der axum-Router
//! und die Gateway-Logik laufen echt (tower-oneshot, kein Netzwerk).
//!
//! Prover-Entscheidungen, wo der Vertrag die Form offenlässt (dem Smith als
//! Implementierungsvorgabe gemeldet):
//! - `ports::SoapClient::submit(&self, request: &SubmitCalculationRequest,
//!   traceparent: Option<&str>) -> Result<(), SoapError>`; das Ergebnis kommt
//!   ausschließlich über den Stream, die 202-Annahme prüft der echte Client.
//! - `ports::SoapError` ist ein Enum mit `Fault(String)` (Client-Fault → 422)
//!   und `Transport(String)` (Transport-/Envelope-/Server-Fehler → 502).
//! - `ports::ResultReader::read_result(&self, calculation_id: &str) ->
//!   Result<StreamOutcome, RedisError>`; `StreamOutcome` ist ein Enum mit
//!   `Result(StreamResult)`, `ErrorEvent` und `Timeout` (kein Eintrag im
//!   Wartefenster ist kein Fehler, sondern ein eigenes Ergebnis).
//! - `StreamResult` trägt alle sieben Nutzfelder als `String` (inkl.
//!   `traceparent`); die REST-Antwort reicht sie bitidentisch durch.
//! - `RedisError`, `HistoryError`, `ForwardError` und `ConfigError` garantieren
//!   nur `Display` und einen Konstruktor `new(String)` (bzw. bei ConfigError
//!   nur `Display`); kein `Debug`/`PartialEq`-Zwang, keine unwrap auf diesen
//!   Results.
//! - `ports::HistoryReader::latest(&self) -> Result<Vec<HistoryEntry>,
//!   HistoryError>` liefert bereits sortiert und begrenzt; `HistoryEntry` hat
//!   dieselben sechs Felder wie die REST-Erfolgsantwort (ohne traceparent).
//! - `ports::HealthChecker` hat drei async-Methoden `db_ok`, `redis_ok`,
//!   `collector_ok` (je `bool`), damit die Readiness parallel prüfen kann.
//! - `ports::OtelForwarder::forward(&self, signal: Signal, content_type: &str,
//!   body: &[u8]) -> Result<u16, ForwardError>` liefert den Upstream-Status;
//!   `Signal` ist ein Enum `Traces`/`Metrics`/`Logs` (ohne Trait-Bounds).
//! - `api::AppState` hat fünf öffentliche `Option<Arc<…>>`-Felder
//!   (`soap_client`, `result_reader`, `history_reader`, `health`, `otel`);
//!   `otel` ist `Option<Arc<otel::OtelGateway>>`. `api::router(AppState)`
//!   nimmt den State by value.
//! - `otel::OtelGateway::new(Arc<dyn OtelForwarder>)` plus Zähler-Getter
//!   `accepted_spans`, `failed_spans`, `accepted_metric_points`,
//!   `accepted_log_records` (je `u64`). Zählsemantik: pro erfolgreich
//!   weitergeleitetem Request (Ok, beliebiger Upstream-Status) wird der
//!   Signal-Zähler um 1 erhöht; bei `Err` zählt `failed_spans`. Die Zähler
//!   zählen Requests, keine geparsten Spans/Punkte/Records — das SPECS
//!   fordert nur Ganzzahlen, keine Parse-Tiefe.
//! - 503-Dienstnamen nach dem Muster `{Dienstname} ist noch nicht bereit.`:
//!   `SOAP-Client`, `Redis-Reader`, `Historien-Reader` (wörtlich in §3),
//!   `OTel-Gateway` (wörtlich in §3).
//! - `config::Config`-Defaults (Werte sind nicht spezfiziert, Prover-Wahl in
//!   Analogie zum Backend): backend_soap_url
//!   `http://backend:8001/ws/calculator`, redis_url `redis://mq:6379`,
//!   database_url `postgres://db:5432/calculations`, bind_addr
//!   `0.0.0.0:8000`, otlp_http_addr `http://otel-collector:4318`,
//!   otlp_grpc_addr `0.0.0.0:4317` (Relay-Bind), collector_grpc_addr
//!   `otel-collector:4317` (Relay-Ziel). Map-/Env-Schlüssel sind die
//!   Feldnamen (wie beim Backend).
//! - `soap_client` exponiert die Konstanten `SOAP_ACTION` (unquoted, wird
//!   beim Senden in Anführungszeichen gesetzt), `CONNECT_TIMEOUT` (1 s) und
//!   `READ_TIMEOUT` (2 s); der reqwest-Client muss sie verwenden.
//! - `redis_reader::xread_args(calculation_id) -> Vec<String>` baut das
//!   exakte Kommando `XREAD COUNT 1 BLOCK 5000 STREAMS calc:result:<id> 0-0`.
//! - `db_reader::LATEST_QUERY` ist die SQL-Zeichenkette für die zehn
//!   neuesten Einträge (`FROM calculations`, `ORDER BY created_at DESC,
//!   id DESC`, `LIMIT 10`).
//!
//! JSON-Antworten werden als exakte Strings verglichen (Feldreihenfolge ist
//! Vertrag, §3); die Testumgebung hat kein serde_json. Die vom Frontend
//! vergebene UUIDv4 wird aus dem Fake-SOAP-Protokoll gelesen und dort auf
//! Format (Version 4, Variante) geprüft.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, Bytes};
use axum::extract::State as AxumState;
use axum::http::{header, Request, StatusCode};
use axum::response::Response;
use axum::routing::post;
use axum::Router;
use tokio::net::TcpListener;
use calc_core::soap::SubmitCalculationRequest;
use calc_frontend::api::{router, AppState};
use calc_frontend::config::Config;
use calc_frontend::db_reader::LATEST_QUERY;
use calc_frontend::otel::{HttpOtelForwarder, OtelGateway};
use calc_frontend::ports::{
    ForwardError, HealthChecker, HistoryEntry, HistoryError, HistoryReader, OtelForwarder,
    RedisError, ResultReader, Signal, SoapClient, SoapError, StreamOutcome, StreamResult,
};
use calc_frontend::redis_reader::xread_args;
use calc_frontend::soap_client::{
    read_error_body, ChunkSource, CONNECT_TIMEOUT, READ_TIMEOUT, SOAP_ACTION,
};
use http_body_util::BodyExt;
use tower::ServiceExt;

const SOAP_NS: &str = "urn:verteilter-taschenrechner:soap:v1";
const TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
const CREATED_AT: &str = "2026-12-06T12:00:00Z";
const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";

// Wörtliche Meldungen aus docs/SPECS.md §3.
const DIV_ZERO_DETAIL: &str = "Null ist als Divisor nicht erlaubt.";
const SOAP_FAULT_PREFIX: &str = "Das Backend hat die Berechnung abgelehnt: ";
const SOAP_TRANSPORT_PREFIX: &str = "Der SOAP-Aufruf an das Backend ist fehlgeschlagen: ";
const BACKEND_ERROR_DETAIL: &str = "Die Backend-Berechnung ist fehlgeschlagen: Berechnung fehlgeschlagen";
const REDIS_DOWN_DETAIL: &str =
    "Der Redis-Stream ist nicht erreichbar: Der Redis-Stream konnte nicht gelesen werden.";
const WAIT_TIMEOUT_DETAIL: &str =
    "Beim Warten auf das Berechnungsergebnis ist eine Zeitüberschreitung aufgetreten.";
const HISTORY_UNBOUND_DETAIL: &str = "Historien-Reader ist noch nicht bereit.";
const OTEL_UNBOUND_DETAIL: &str = "OTel-Gateway ist noch nicht bereit.";
const SOAP_UNBOUND_DETAIL: &str = "SOAP-Client ist noch nicht bereit.";
const READER_UNBOUND_DETAIL: &str = "Redis-Reader ist noch nicht bereit.";
const OTLP_LIMIT_DETAIL: &str = "OTLP-Payload überschreitet das Limit von 262144 Bytes.";
const OTLP_TYPE_DETAIL: &str = "Nur application/json oder application/x-protobuf werden unterstützt.";
const OTLP_LENGTH_DETAIL: &str = "Der Content-Length-Header ist ungültig.";
const COLLECTOR_DOWN_PREFIX: &str = "Der OTel-Collector ist nicht erreichbar: ";

const OTLP_LIMIT_BYTES: usize = 262144;
/// Obergrenze für den aus dem SOAP-Fehler übernommenen Fehlertext (64 KiB).
const SOAP_ERROR_TEXT_LIMIT_BYTES: usize = 65536;

// ---------------------------------------------------------------------
// Hilfsfunktionen
// ---------------------------------------------------------------------

/// Antwort-Body als UTF-8-String.
async fn body_string(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Exakter JSON-Fehlerbody `{"detail":"…"}`.
fn detail_json(message: &str) -> String {
    format!("{{\"detail\":\"{message}\"}}")
}

/// Dekodiert ein JSON-String-Literal (inklusive umgebender
/// Anführungszeichen) und liefert (Wert, verbrauchte Bytes). Panikt bei
/// ungültigen Escapes, rohen Steuerzeichen oder fehlendem Schluss.
fn decode_json_string(input: &str) -> (String, usize) {
    let mut chars = input.char_indices();
    match chars.next() {
        Some((_, '"')) => {}
        _ => panic!("JSON-String muss mit '\"' beginnen: {input}"),
    }
    let mut out = String::new();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '"' => return (out, index + 1),
            '\\' => {
                let (_, escape) = chars.next().expect("abgeschnittenes JSON-Escape");
                match escape {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'b' => out.push('\u{0008}'),
                    'f' => out.push('\u{000C}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let mut code = 0u32;
                        for _ in 0..4 {
                            let (_, hex) = chars.next().expect("abgeschnittenes \\u");
                            code = code * 16 + hex.to_digit(16).expect("ungültiges \\u-Hex");
                        }
                        out.push(char::from_u32(code).expect("ungültiger \\u-Codepoint"));
                    }
                    other => panic!("ungültiges JSON-Escape: \\{other}"),
                }
            }
            c if (c as u32) < 0x20 => panic!("rohes Steuerzeichen im JSON-String: {c:?}"),
            c => out.push(c),
        }
    }
    panic!("JSON-String ohne schließendes Anführungszeichen: {input}")
}

/// Prüft, dass `body` exakt das JSON-Objekt `{"detail":"…"}` ist, und
/// liefert den dekodierten `detail`-Wert. Ungültiges JSON panikt.
fn detail_value(body: &str) -> String {
    let rest = match body.strip_prefix("{\"detail\":") {
        Some(rest) => rest,
        None => panic!("Fehlerantwort muss mit {{\"detail\": beginnen: {body}"),
    };
    let (value, used) = decode_json_string(rest);
    assert_eq!(
        &rest[used..],
        "}",
        "Fehlerantwort muss nach dem detail-Wert enden: {body}"
    );
    value
}

/// Prüft das UUIDv4-Format: 36 Zeichen, Bindestriche an 8/13/18/23,
/// Version `4` an Position 14, Variante 8/9/a/b an Position 19.
fn assert_uuid_v4(id: &str) {
    assert_eq!(id.len(), 36, "UUID-Länge muss 36 sein, war: {id}");
    let chars: Vec<char> = id.chars().collect();
    for (index, ch) in chars.iter().enumerate() {
        match index {
            8 | 13 | 18 | 23 => assert_eq!(*ch, '-', "Bindestrich fehlt an {index}: {id}"),
            14 => assert_eq!(*ch, '4', "UUID-Version muss 4 sein: {id}"),
            19 => assert!(
                matches!(*ch, '8' | '9' | 'a' | 'b' | 'A' | 'B'),
                "UUID-Variante muss 8/9/a/b sein: {id}"
            ),
            _ => assert!(
                ch.is_ascii_hexdigit(),
                "UUID-Zeichen {ch:?} an {index} ist keine Hexziffer: {id}"
            ),
        }
    }
}

fn post_json(uri: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn calculate_request(body: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/api/calculate")
        .header(header::CONTENT_TYPE, "application/json")
        .header("traceparent", TRACEPARENT)
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn get(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

fn empty_state() -> AppState {
    AppState {
        soap_client: None,
        result_reader: None,
        history_reader: None,
        health: None,
        otel: None,
    }
}

/// Erfolgs-JSON für calculate/history in der verbindlichen Feldreihenfolge.
fn calculation_json(
    calculation_id: &str,
    operand_a: &str,
    operator: &str,
    operand_b: &str,
    result: &str,
    created_at: &str,
) -> String {
    format!(
        "{{\"calculation_id\":\"{calculation_id}\",\"operand_a\":\"{operand_a}\",\"operator\":\"{operator}\",\"operand_b\":\"{operand_b}\",\"result\":\"{result}\",\"created_at\":\"{created_at}\"}}"
    )
}

/// Health-JSON mit den acht Feldern in der verbindlichen Reihenfolge.
fn health_json(
    status: &str,
    db: &str,
    mq: &str,
    collector_healthy: bool,
    accepted_spans: u64,
    failed_spans: u64,
    accepted_metric_points: u64,
    accepted_log_records: u64,
) -> String {
    format!(
        "{{\"status\":\"{status}\",\"db\":\"{db}\",\"mq\":\"{mq}\",\"collector_healthy\":{collector_healthy},\"accepted_spans\":{accepted_spans},\"failed_spans\":{failed_spans},\"accepted_metric_points\":{accepted_metric_points},\"accepted_log_records\":{accepted_log_records}}}"
    )
}

// ---------------------------------------------------------------------
// Deterministische Fakes
// ---------------------------------------------------------------------

/// SOAP-Client-Fake: protokolliert "soap", zeichnet Request und traceparent
/// auf. `fail_kind` schaltet Client-Fault bzw. Transportfehler ein.
struct FakeSoapClient {
    order: Arc<Mutex<Vec<String>>>,
    submitted: Arc<Mutex<Vec<(SubmitCalculationRequest, Option<String>)>>>,
    fail_kind: Option<&'static str>,
    fail_message: String,
}

#[async_trait]
impl SoapClient for FakeSoapClient {
    async fn submit(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
    ) -> Result<(), SoapError> {
        self.order.lock().unwrap().push("soap".to_string());
        self.submitted
            .lock()
            .unwrap()
            .push((request.clone(), traceparent.map(str::to_string)));
        match self.fail_kind {
            Some("fault") => Err(SoapError::Fault(self.fail_message.clone())),
            Some("transport") => Err(SoapError::Transport(self.fail_message.clone())),
            _ => Ok(()),
        }
    }
}

/// Redis-Reader-Fake: protokolliert "xread" und die gelesene calculation_id.
/// Modus: Erfolg (festes Payload mit übergebener ID), Fehler-Event, Timeout
/// oder Redis-Fehler mit rohem Text (der darf die Antwort nicht erreichen).
struct FakeResultReader {
    order: Arc<Mutex<Vec<String>>>,
    reads: Arc<Mutex<Vec<String>>>,
    mode: &'static str,
    raw_error: String,
}

#[async_trait]
impl ResultReader for FakeResultReader {
    async fn read_result(&self, calculation_id: &str) -> Result<StreamOutcome, RedisError> {
        self.order.lock().unwrap().push("xread".to_string());
        self.reads.lock().unwrap().push(calculation_id.to_string());
        match self.mode {
            "ok" => Ok(StreamOutcome::Result(StreamResult {
                calculation_id: calculation_id.to_string(),
                operand_a: "0.1".to_string(),
                operator: "+".to_string(),
                operand_b: "0.2".to_string(),
                result: "0.3".to_string(),
                created_at: CREATED_AT.to_string(),
                traceparent: TRACEPARENT.to_string(),
            })),
            "error_event" => Ok(StreamOutcome::ErrorEvent),
            "timeout" => Ok(StreamOutcome::Timeout),
            "redis_error" => Err(RedisError::new(self.raw_error.clone())),
            other => panic!("unbekannter FakeResultReader-Modus: {other}"),
        }
    }
}

/// State mit SOAP- und Redis-Fakes für die calculate-Tests.
fn calculate_state(
    soap_fail: Option<(&'static str, &str)>,
    read_mode: &'static str,
    raw_error: &str,
) -> (AppState, Arc<FakeSoapClient>, Arc<FakeResultReader>) {
    let order = Arc::new(Mutex::new(Vec::new()));
    let soap = Arc::new(FakeSoapClient {
        order: Arc::clone(&order),
        submitted: Arc::new(Mutex::new(Vec::new())),
        fail_kind: soap_fail.map(|(kind, _)| kind),
        fail_message: soap_fail.map(|(_, message)| message.to_string()).unwrap_or_default(),
    });
    let reader = Arc::new(FakeResultReader {
        order: Arc::clone(&order),
        reads: Arc::new(Mutex::new(Vec::new())),
        mode: read_mode,
        raw_error: raw_error.to_string(),
    });
    let state = AppState {
        soap_client: Some(soap.clone()),
        result_reader: Some(reader.clone()),
        ..empty_state()
    };
    (state, soap, reader)
}

/// Zehn deterministische Historieneinträge, neueste zuerst.
fn history_entries() -> Vec<HistoryEntry> {
    (0..10)
        .map(|i| HistoryEntry {
            calculation_id: format!("00000000-0000-4000-8000-00000000000{i}"),
            operand_a: format!("{i}"),
            operator: "+".to_string(),
            operand_b: "1".to_string(),
            result: format!("{}", i + 1),
            created_at: format!("2026-12-06T12:00:0{}Z", 9 - i),
        })
        .collect()
}

struct FakeHistoryReader {
    entries: Vec<HistoryEntry>,
    fail_message: Option<String>,
    calls: Arc<Mutex<usize>>,
}

#[async_trait]
impl HistoryReader for FakeHistoryReader {
    async fn latest(&self) -> Result<Vec<HistoryEntry>, HistoryError> {
        *self.calls.lock().unwrap() += 1;
        match &self.fail_message {
            Some(message) => Err(HistoryError::new(message.clone())),
            None => Ok(self.entries.clone()),
        }
    }
}

struct FakeHealth {
    db: bool,
    mq: bool,
    collector: bool,
}

#[async_trait]
impl HealthChecker for FakeHealth {
    async fn db_ok(&self) -> bool {
        self.db
    }
    async fn redis_ok(&self) -> bool {
        self.mq
    }
    async fn collector_ok(&self) -> bool {
        self.collector
    }
}

/// Collector-Fake: zeichnet (Signal-Name, Content-Type, Body) auf und
/// liefert einen festen Upstream-Status oder einen Verbindungsfehler.
struct FakeForwarder {
    calls: Arc<Mutex<Vec<(String, String, Vec<u8>)>>>,
    /// Authorization-Header je Aufruf (None = kein Header).
    authorizations: Arc<Mutex<Vec<Option<String>>>>,
    status: u16,
    fail_message: Option<String>,
}

#[async_trait]
impl OtelForwarder for FakeForwarder {
    async fn forward(
        &self,
        signal: Signal,
        content_type: &str,
        body: &[u8],
    ) -> Result<u16, ForwardError> {
        let name = match signal {
            Signal::Traces => "traces",
            Signal::Metrics => "metrics",
            Signal::Logs => "logs",
        };
        self.calls.lock().unwrap().push((
            name.to_string(),
            content_type.to_string(),
            body.to_vec(),
        ));
        match &self.fail_message {
            Some(message) => Err(ForwardError::new(message.clone())),
            None => Ok(self.status),
        }
    }

    async fn forward_with_authorization(
        &self,
        signal: Signal,
        content_type: &str,
        body: &[u8],
        authorization: Option<&str>,
    ) -> Result<u16, ForwardError> {
        self.authorizations
            .lock()
            .unwrap()
            .push(authorization.map(str::to_string));
        self.forward(signal, content_type, body).await
    }
}

fn otel_state(
    status: u16,
    fail_message: Option<&str>,
) -> (AppState, Arc<FakeForwarder>) {
    let forwarder = Arc::new(FakeForwarder {
        calls: Arc::new(Mutex::new(Vec::new())),
        authorizations: Arc::new(Mutex::new(Vec::new())),
        status,
        fail_message: fail_message.map(str::to_string),
    });
    let gateway = Arc::new(OtelGateway::new(forwarder.clone()));
    let state = AppState {
        otel: Some(gateway),
        ..empty_state()
    };
    (state, forwarder)
}

fn post_otel(path: &str, content_type: &str, body: Vec<u8>) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(path)
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(body))
        .unwrap()
}

// ---------------------------------------------------------------------
// POST /api/calculate — Erfolg, UUIDv4, SOAP-Request, Feldreihenfolge
// ---------------------------------------------------------------------

/// Gültiger Request → 200 (die 202-Annahme ist der SOAP-Hop, §4); das
/// Frontend vergibt eine frische UUIDv4 je Request, reicht sie an den
/// SOAP-Client (mit traceparent) und danach an XREAD weiter; die Antwort
/// trägt die Stream-Werte bitidentisch in der verbindlichen Feldreihenfolge.
#[tokio::test(flavor = "multi_thread")]
async fn calculate_success_returns_200_with_uuid_v4_and_ordered_stream_fields() {
    let (state, soap, reader) = calculate_state(None, "ok", "");

    let response = router(state)
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();

    assert_eq!(response.status().as_u16(), 200);
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .expect("Content-Type-Header fehlt")
        .to_str()
        .unwrap();
    assert!(
        content_type.starts_with("application/json"),
        "Content-Type muss application/json sein, war: {content_type}"
    );

    let submitted = soap.submitted.lock().unwrap();
    assert_eq!(submitted.len(), 1, "genau ein SOAP-Aufruf erwartet");
    let (request, traceparent) = &submitted[0];
    assert_uuid_v4(&request.calculation_id);
    assert_eq!(request.operand_a, "0.1");
    assert_eq!(request.operator, "+");
    assert_eq!(request.operand_b, "0.2");
    assert_eq!(
        traceparent.as_deref(),
        Some(TRACEPARENT),
        "traceparent muss an den SOAP-Client propagiert werden"
    );

    assert_eq!(
        *reader.reads.lock().unwrap(),
        vec![request.calculation_id.clone()],
        "XREAD muss exakt die vergebene calculation_id lesen"
    );
    assert_eq!(
        *soap.order.lock().unwrap(),
        vec!["soap".to_string(), "xread".to_string()],
        "Reihenfolge muss SOAP vor XREAD sein"
    );

    let expected = calculation_json(
        &request.calculation_id,
        "0.1",
        "+",
        "0.2",
        "0.3",
        CREATED_AT,
    );
    assert_eq!(
        body_string(response).await,
        expected,
        "Antwort muss die Stream-Felder bitidentisch in §3-Reihenfolge tragen"
    );
}

/// Jeder Request erhält eine neue UUIDv4; numerische JSON-Operanden werden
/// als Dezimalstrings normalisiert (kein Gleitkomma-Artefakt).
#[tokio::test(flavor = "multi_thread")]
async fn calculate_accepts_numeric_operands_and_issues_fresh_uuid_per_request() {
    let (state, soap, _reader) = calculate_state(None, "ok", "");
    let app = router(state);

    let first = app
        .clone()
        .oneshot(calculate_request(
            "{\"operand_a\":0.1,\"operator\":\"+\",\"operand_b\":0.2}",
        ))
        .await
        .unwrap();
    assert_eq!(first.status().as_u16(), 200);
    let second = app
        .oneshot(calculate_request(
            "{\"operand_a\":0.1,\"operator\":\"+\",\"operand_b\":0.2}",
        ))
        .await
        .unwrap();
    assert_eq!(second.status().as_u16(), 200);

    let submitted = soap.submitted.lock().unwrap();
    assert_eq!(submitted.len(), 2);
    let id_first = submitted[0].0.calculation_id.clone();
    let id_second = submitted[1].0.calculation_id.clone();
    assert_uuid_v4(&id_first);
    assert_uuid_v4(&id_second);
    assert_ne!(id_first, id_second, "je Request muss eine neue UUID vergeben werden");
    assert_eq!(submitted[0].0.operand_a, "0.1");
    assert_eq!(submitted[0].0.operand_b, "0.2");

    let expected = calculation_json(&id_first, "0.1", "+", "0.2", "0.3", CREATED_AT);
    assert_eq!(body_string(first).await, expected);
}

// ---------------------------------------------------------------------
// POST /api/calculate — Validierung und Fehlerpfade (wörtliche Meldungen)
// ---------------------------------------------------------------------

/// Division durch Null → 422 mit wörtlicher Meldung; ungültige Operanden,
/// boolesche Operanden und fehlende Felder → 422 mit `detail`. Kein
/// SOAP-Aufruf bei abgelehnter Eingabe (§2: kein Datenbankeintrag).
#[tokio::test(flavor = "multi_thread")]
async fn calculate_rejects_invalid_input_with_422_and_never_calls_soap() {
    let (state, soap, reader) = calculate_state(None, "ok", "");
    let app = router(state);

    let div_zero = app
        .clone()
        .oneshot(calculate_request(
            "{\"operand_a\":\"1\",\"operator\":\"/\",\"operand_b\":\"0\"}",
        ))
        .await
        .unwrap();
    assert_eq!(div_zero.status().as_u16(), 422);
    assert_eq!(body_string(div_zero).await, detail_json(DIV_ZERO_DETAIL));

    for body in [
        "{\"operand_a\":\"abc\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        "{\"operand_a\":true,\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        "{\"operand_a\":\"1\",\"operator\":\"%\",\"operand_b\":\"2\"}",
        "{\"operand_a\":\"1\",\"operator\":\"+\"}",
    ] {
        let response = app.clone().oneshot(calculate_request(body)).await.unwrap();
        assert_eq!(
            response.status().as_u16(),
            422,
            "Eingabe {body} hätte 422 liefern müssen"
        );
        let text = body_string(response).await;
        assert!(
            text.contains("\"detail\""),
            "Fehlerantwort muss das Feld detail tragen: {text}"
        );
    }

    assert!(
        soap.submitted.lock().unwrap().is_empty(),
        "abgelehnte Eingaben dürfen keinen SOAP-Aufruf auslösen"
    );
    assert!(
        reader.reads.lock().unwrap().is_empty(),
        "abgelehnte Eingaben dürfen kein XREAD auslösen"
    );
}

/// SOAP-Client-Fault → 422 mit `Das Backend hat die Berechnung abgelehnt:
/// {Fault-Text}`; Transportfehler → 502 mit `Der SOAP-Aufruf an das Backend
/// ist fehlgeschlagen: {Fehlertext}`. In beiden Fällen kein XREAD.
#[tokio::test(flavor = "multi_thread")]
async fn calculate_maps_soap_fault_to_422_and_transport_error_to_502() {
    let (state, _soap, reader) =
        calculate_state(Some(("fault", "Ungültige Eingabe.")), "ok", "");
    let response = router(state)
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 422);
    assert_eq!(
        body_string(response).await,
        detail_json(&format!("{SOAP_FAULT_PREFIX}Ungültige Eingabe."))
    );
    assert!(reader.reads.lock().unwrap().is_empty());

    let (state, _soap, reader) =
        calculate_state(Some(("transport", "Connection refused")), "ok", "");
    let response = router(state)
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 502);
    assert_eq!(
        body_string(response).await,
        detail_json(&format!("{SOAP_TRANSPORT_PREFIX}Connection refused"))
    );
    assert!(reader.reads.lock().unwrap().is_empty());
}

/// Ein SOAP-Transportfehler mit über 64 KiB Text → 502 mit der
/// spezifizierten Meldung; der Fehlertext wird auf höchstens 64 KiB
/// gekürzt, ohne Panik (mehrbytige UTF-8-Zeichen dürfen nicht mitten im
/// Zeichen abgeschnitten werden) und ohne OOM.
#[tokio::test(flavor = "multi_thread")]
async fn calculate_truncates_oversized_soap_transport_text_to_64_kib() {
    // '€' ist drei Bytes lang; 70000 Zeichen sind ~205 KiB und die Grenze
    // 65536 ist kein Zeichengrenze-Bytes-Index.
    let huge = format!("Fehler {}", "€".repeat(70_000));
    assert!(huge.len() > SOAP_ERROR_TEXT_LIMIT_BYTES);

    let (state, _soap, _reader) = calculate_state(Some(("transport", &huge)), "ok", "");
    let response = router(state)
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();

    assert_eq!(response.status().as_u16(), 502);
    let detail = detail_value(&body_string(response).await);
    let text = detail
        .strip_prefix(SOAP_TRANSPORT_PREFIX)
        .unwrap_or_else(|| panic!("502-Detail muss die spezifizierte Meldung tragen"));
    assert!(
        text.starts_with("Fehler "),
        "gekürzter Text muss den Anfang des Fehlers behalten"
    );
    assert!(
        text.len() <= SOAP_ERROR_TEXT_LIMIT_BYTES,
        "SOAP-Fehlertext muss auf höchstens 64 KiB gekürzt werden, war {} Bytes",
        text.len()
    );
}

/// Ein SOAP-Fault mit Anführungszeichen und Backslash im faultstring → 422;
/// die HTTP-Antwort ist gültiges JSON und trägt den faultstring
/// unverfälscht als `detail`-Wert.
#[tokio::test(flavor = "multi_thread")]
async fn calculate_escapes_soap_fault_text_with_quotes_and_backslash_as_valid_json() {
    let fault = r#"Fehler "zitat" \ pfad"#;
    let (state, _soap, _reader) = calculate_state(Some(("fault", fault)), "ok", "");

    let response = router(state)
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();

    assert_eq!(response.status().as_u16(), 422);
    let body = body_string(response).await;
    assert_eq!(
        detail_value(&body),
        format!("{SOAP_FAULT_PREFIX}{fault}"),
        "faultstring muss unverfälscht im detail stehen: {body}"
    );
}

/// XREAD-Timeout → 504, Fehler-Event → 502, Redis-Fehler → 502 — jeweils
/// mit der wörtlichen Meldung. Der rohe Redis-Fehlertext verlässt das
/// Frontend nicht (die Meldung ist fix, §3).
#[tokio::test(flavor = "multi_thread")]
async fn calculate_maps_stream_timeout_error_event_and_redis_failure() {
    let (state, _soap, _reader) = calculate_state(None, "timeout", "");
    let response = router(state)
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 504);
    assert_eq!(body_string(response).await, detail_json(WAIT_TIMEOUT_DETAIL));

    let (state, _soap, _reader) = calculate_state(None, "error_event", "");
    let response = router(state)
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 502);
    assert_eq!(
        body_string(response).await,
        detail_json(BACKEND_ERROR_DETAIL)
    );

    let (state, _soap, _reader) =
        calculate_state(None, "redis_error", "connection reset by peer");
    let response = router(state)
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 502);
    let text = body_string(response).await;
    assert_eq!(text, detail_json(REDIS_DOWN_DETAIL));
    assert!(
        !text.contains("connection reset by peer"),
        "roher Redis-Fehlertext darf nicht in der Antwort stehen: {text}"
    );
}

/// Nicht gebundene Dienste → 503 mit `{Dienstname} ist noch nicht bereit.`
#[tokio::test(flavor = "multi_thread")]
async fn calculate_unbound_services_return_503_with_named_detail() {
    let response = router(empty_state())
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 503);
    assert_eq!(body_string(response).await, detail_json(SOAP_UNBOUND_DETAIL));

    let order = Arc::new(Mutex::new(Vec::new()));
    let soap = Arc::new(FakeSoapClient {
        order,
        submitted: Arc::new(Mutex::new(Vec::new())),
        fail_kind: None,
        fail_message: String::new(),
    });
    let state = AppState {
        soap_client: Some(soap),
        ..empty_state()
    };
    let response = router(state)
        .oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 503);
    assert_eq!(body_string(response).await, detail_json(READER_UNBOUND_DETAIL));
}

// ---------------------------------------------------------------------
// GET /api/history — zehn Einträge, Feldreihenfolge, 503 unbound
// ---------------------------------------------------------------------

/// Zehn Einträge, neueste zuerst, jeder in der Erfolgs-Feldreihenfolge;
/// exakt das Feld `items`. Der Reader wird einmal aufgerufen.
#[tokio::test(flavor = "multi_thread")]
async fn history_returns_ten_entries_in_contract_field_order() {
    let calls = Arc::new(Mutex::new(0));
    let reader = Arc::new(FakeHistoryReader {
        entries: history_entries(),
        fail_message: None,
        calls: calls.clone(),
    });
    let state = AppState {
        history_reader: Some(reader),
        ..empty_state()
    };

    let response = router(state).oneshot(get("/api/history")).await.unwrap();

    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(*calls.lock().unwrap(), 1);
    let expected_items: Vec<String> = history_entries()
        .iter()
        .map(|entry| {
            calculation_json(
                &entry.calculation_id,
                &entry.operand_a,
                &entry.operator,
                &entry.operand_b,
                &entry.result,
                &entry.created_at,
            )
        })
        .collect();
    assert_eq!(
        body_string(response).await,
        format!("{{\"items\":[{}]}}", expected_items.join(",")),
        "items muss genau die zehn Einträge in §3-Feldreihenfolge tragen"
    );
}

/// Leerer Verlauf → `{"items":[]}`.
#[tokio::test(flavor = "multi_thread")]
async fn history_empty_returns_empty_items_array() {
    let reader = Arc::new(FakeHistoryReader {
        entries: Vec::new(),
        fail_message: None,
        calls: Arc::new(Mutex::new(0)),
    });
    let state = AppState {
        history_reader: Some(reader),
        ..empty_state()
    };

    let response = router(state).oneshot(get("/api/history")).await.unwrap();

    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(body_string(response).await, "{\"items\":[]}");
}

/// Nicht gebundener Reader → 503 mit wörtlicher Meldung (§3).
#[tokio::test(flavor = "multi_thread")]
async fn history_unbound_reader_returns_503_with_verbatim_detail() {
    let response = router(empty_state())
        .oneshot(get("/api/history"))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 503);
    assert_eq!(
        body_string(response).await,
        detail_json(HISTORY_UNBOUND_DETAIL)
    );
}

// ---------------------------------------------------------------------
// GET /api/health — acht Felder, Readiness-Status, Zähler
// ---------------------------------------------------------------------

/// DB und Redis erreichbar → 200, alle acht Felder in der verbindlichen
/// Reihenfolge; die Zähler spiegeln die weitergeleiteten OTLP-Requests.
#[tokio::test(flavor = "multi_thread")]
async fn health_returns_200_with_ordered_fields_and_gateway_counters() {
    let (mut state, forwarder) = otel_state(200, None);
    state.health = Some(Arc::new(FakeHealth {
        db: true,
        mq: true,
        collector: true,
    }));
    let app = router(state);

    for (path, body) in [
        ("/otel/v1/traces", "{\"resourceSpans\":[]}"),
        ("/otel/v1/metrics", "{\"resourceMetrics\":[]}"),
        ("/otel/v1/logs", "{\"resourceLogs\":[]}"),
    ] {
        let response = app
            .clone()
            .oneshot(post_otel(path, "application/json", body.as_bytes().to_vec()))
            .await
            .unwrap();
        assert_eq!(response.status().as_u16(), 200, "OTLP-POST {path}");
    }
    assert_eq!(forwarder.calls.lock().unwrap().len(), 3);

    let response = app.oneshot(get("/api/health")).await.unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(
        body_string(response).await,
        health_json("ok", "ok", "ok", true, 1, 0, 1, 1),
        "Health muss die acht Felder in §3-Reihenfolge mit den Zählern tragen"
    );
}

/// Collector down ändert den Readiness-Status nicht: 200, aber
/// `collector_healthy:false` und `status:"degraded"`.
#[tokio::test(flavor = "multi_thread")]
async fn health_collector_down_stays_200_but_degraded() {
    let mut state = empty_state();
    state.health = Some(Arc::new(FakeHealth {
        db: true,
        mq: true,
        collector: false,
    }));

    let response = router(state).oneshot(get("/api/health")).await.unwrap();

    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(
        body_string(response).await,
        health_json("degraded", "ok", "ok", false, 0, 0, 0, 0)
    );
}

/// DB oder Redis down → 503 mit `status:"degraded"` und jeweiligem `down`.
#[tokio::test(flavor = "multi_thread")]
async fn health_db_or_redis_down_returns_503() {
    for (db, mq, expected_db, expected_mq) in [
        (false, true, "down", "ok"),
        (true, false, "ok", "down"),
        (false, false, "down", "down"),
    ] {
        let mut state = empty_state();
        state.health = Some(Arc::new(FakeHealth {
            db,
            mq,
            collector: true,
        }));
        let response = router(state).oneshot(get("/api/health")).await.unwrap();
        assert_eq!(
            response.status().as_u16(),
            503,
            "db={db} mq={mq} hätte 503 liefern müssen"
        );
        assert_eq!(
            body_string(response).await,
            health_json("degraded", expected_db, expected_mq, true, 0, 0, 0, 0)
        );
    }
}

/// Fehlgeschlagener Traces-Export zählt `failed_spans`, nicht
/// `accepted_spans`.
#[tokio::test(flavor = "multi_thread")]
async fn health_counts_failed_span_exports_separately() {
    let (mut state, _forwarder) = otel_state(200, Some("Verbindung abgelehnt"));
    state.health = Some(Arc::new(FakeHealth {
        db: true,
        mq: true,
        collector: true,
    }));
    let app = router(state);

    let response = app
        .clone()
        .oneshot(post_otel(
            "/otel/v1/traces",
            "application/json",
            b"{}".to_vec(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 502);

    let response = app.oneshot(get("/api/health")).await.unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(
        body_string(response).await,
        health_json("ok", "ok", "ok", true, 0, 1, 0, 0)
    );
}

/// Nicht gebundener Health-Checker → 503, db/mq down, collector_healthy
/// false, Zähler null.
#[tokio::test(flavor = "multi_thread")]
async fn health_unbound_checker_returns_503_degraded() {
    let response = router(empty_state())
        .oneshot(get("/api/health"))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 503);
    assert_eq!(
        body_string(response).await,
        health_json("degraded", "down", "down", false, 0, 0, 0, 0)
    );
}

/// GET /healthz → 200 `{"status":"ok"}` ohne Abhängigkeiten (§3).
#[tokio::test(flavor = "multi_thread")]
async fn healthz_returns_200_ok_without_dependencies() {
    let response = router(empty_state())
        .oneshot(get("/healthz"))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(body_string(response).await, "{\"status\":\"ok\"}");
}

// ---------------------------------------------------------------------
// OTLP-Gateway — Weiterleitung, Limits, Statuscodes, 503 unbound
// ---------------------------------------------------------------------

/// Gültige Pfade für traces/metrics/logs: Body und Content-Type werden
/// unverändert weitergereicht (charset wird toleriert), der Upstream-Status
/// wird übernommen.
#[tokio::test(flavor = "multi_thread")]
async fn otel_gateway_forwards_body_and_content_type_unchanged_and_adopts_status() {
    let (state, forwarder) = otel_state(200, None);
    let app = router(state);
    let body = b"{\"resourceSpans\":[{\"name\":\"ui.calculate\"}]}".to_vec();

    let response = app
        .clone()
        .oneshot(post_otel(
            "/otel/v1/traces",
            "application/json; charset=utf-8",
            body.clone(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);

    let protobuf = vec![0x0a_u8, 0x02, 0x08, 0x01];
    let response = app
        .clone()
        .oneshot(post_otel(
            "/otel/v1/metrics",
            "application/x-protobuf",
            protobuf.clone(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);

    let response = app
        .oneshot(post_otel(
            "/otel/v1/logs",
            "application/json",
            b"{\"resourceLogs\":[]}".to_vec(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);

    let calls = forwarder.calls.lock().unwrap();
    assert_eq!(calls.len(), 3);
    assert_eq!(
        calls[0],
        (
            "traces".to_string(),
            "application/json; charset=utf-8".to_string(),
            body
        ),
        "Body und Content-Type müssen unverändert weitergereicht werden"
    );
    assert_eq!(
        calls[1],
        (
            "metrics".to_string(),
            "application/x-protobuf".to_string(),
            protobuf
        )
    );
    assert_eq!(calls[2].0, "logs");

    // Upstream-Status wird übernommen, auch wenn er kein 2xx ist.
    let (state, _forwarder) = otel_state(429, None);
    let response = router(state)
        .oneshot(post_otel(
            "/otel/v1/traces",
            "application/json",
            b"{}".to_vec(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 429);
}

/// Payload über 262144 Byte → 413 mit wörtlicher Meldung; exakt 262144
/// Byte werden noch weitergereicht. Kein Forwarding bei Überschreitung.
#[tokio::test(flavor = "multi_thread")]
async fn otel_gateway_enforces_256_kib_limit_with_verbatim_message() {
    let (state, forwarder) = otel_state(200, None);
    let app = router(state);

    let too_big = vec![b'x'; OTLP_LIMIT_BYTES + 1];
    let response = app
        .clone()
        .oneshot(post_otel("/otel/v1/traces", "application/json", too_big))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 413);
    assert_eq!(body_string(response).await, detail_json(OTLP_LIMIT_DETAIL));
    assert!(
        forwarder.calls.lock().unwrap().is_empty(),
        "übergroße Payloads dürfen nicht weitergereicht werden"
    );

    let at_limit = vec![b'x'; OTLP_LIMIT_BYTES];
    let response = app
        .oneshot(post_otel("/otel/v1/traces", "application/json", at_limit))
        .await
        .unwrap();
    assert_eq!(
        response.status().as_u16(),
        200,
        "exakt 262144 Byte müssen noch zulässig sein"
    );
    assert_eq!(forwarder.calls.lock().unwrap().len(), 1);
}

/// Anderer Content-Type → 415, ungültiger Content-Length → 400 — jeweils
/// mit wörtlicher Meldung und ohne Forwarding.
#[tokio::test(flavor = "multi_thread")]
async fn otel_gateway_rejects_wrong_content_type_and_invalid_content_length() {
    let (state, forwarder) = otel_state(200, None);
    let app = router(state);

    let response = app
        .clone()
        .oneshot(post_otel("/otel/v1/traces", "text/plain", b"hallo".to_vec()))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 415);
    assert_eq!(body_string(response).await, detail_json(OTLP_TYPE_DETAIL));

    let request = Request::builder()
        .method("POST")
        .uri("/otel/v1/traces")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, "abc")
        .body(Body::from("{}"))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status().as_u16(), 400);
    assert_eq!(body_string(response).await, detail_json(OTLP_LENGTH_DETAIL));

    assert!(
        forwarder.calls.lock().unwrap().is_empty(),
        "abgelehnte Requests dürfen nicht weitergereicht werden"
    );
}

/// Methode ungleich POST → 405; unbekannter OTLP-Pfad → 404.
#[tokio::test(flavor = "multi_thread")]
async fn otel_gateway_rejects_non_post_with_405_and_unknown_paths_with_404() {
    let (state, forwarder) = otel_state(200, None);
    let app = router(state);

    let response = app
        .clone()
        .oneshot(get("/otel/v1/traces"))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 405);

    for path in ["/otel/v1/unknown", "/otel/other", "/otel/"] {
        let response = app
            .clone()
            .oneshot(post_otel(path, "application/json", b"{}".to_vec()))
            .await
            .unwrap();
        assert_eq!(
            response.status().as_u16(),
            404,
            "Pfad {path} hätte 404 liefern müssen"
        );
    }
    assert!(forwarder.calls.lock().unwrap().is_empty());
}

/// Collector nicht erreichbar → 502 mit `Der OTel-Collector ist nicht
/// erreichbar: {Fehlertext}`.
#[tokio::test(flavor = "multi_thread")]
async fn otel_gateway_collector_unreachable_returns_502_with_error_text() {
    let (state, _forwarder) = otel_state(200, Some("Verbindung abgelehnt"));
    let response = router(state)
        .oneshot(post_otel(
            "/otel/v1/traces",
            "application/json",
            b"{}".to_vec(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 502);
    assert_eq!(
        body_string(response).await,
        detail_json(&format!("{COLLECTOR_DOWN_PREFIX}Verbindung abgelehnt"))
    );
}

/// Nicht gebundenes Gateway → 503 mit wörtlicher Meldung (§3).
#[tokio::test(flavor = "multi_thread")]
async fn otel_gateway_unbound_returns_503_with_verbatim_detail() {
    let response = router(empty_state())
        .oneshot(post_otel(
            "/otel/v1/traces",
            "application/json",
            b"{}".to_vec(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 503);
    assert_eq!(body_string(response).await, detail_json(OTEL_UNBOUND_DETAIL));
}

// ---------------------------------------------------------------------
// soap_client / redis_reader / db_reader — Vertrag ohne Netzwerk
// ---------------------------------------------------------------------

/// SOAPAction und Timeouts sind Spezifikationswerte (§4/§5): der
/// reqwest-Client muss mit genau diesen Konstanten bauen.
#[test]
fn soap_client_pins_soap_action_and_timeouts() {
    assert_eq!(
        SOAP_ACTION,
        format!("{SOAP_NS}#SubmitCalculation"),
        "SOAPAction muss der normierte Vertrag aus §4 sein"
    );
    assert_eq!(CONNECT_TIMEOUT, Duration::from_secs(1));
    assert_eq!(READ_TIMEOUT, Duration::from_secs(2));
}

/// Synthetische `ChunkSource`: liefert zuerst die vorgegebenen Chunks und
/// danach - wie ein offener Keep-Alive-Stream - unendlich viele leere
/// Chunks, die jeweils den Scheduler abgeben.
struct KeepAliveChunkSource {
    chunks: VecDeque<Bytes>,
}

#[async_trait]
impl ChunkSource for KeepAliveChunkSource {
    type Error = std::convert::Infallible;

    async fn next_chunk(&mut self) -> Result<Option<Bytes>, Self::Error> {
        match self.chunks.pop_front() {
            Some(chunk) => Ok(Some(chunk)),
            None => {
                tokio::task::yield_now().await;
                Ok(Some(Bytes::new()))
            }
        }
    }
}

/// `read_error_body` beendet sich beim ersten leeren Chunk, statt den
/// Stream endlos weiterzupollen: Ergebnis höchstens 64 KiB, gültiges UTF-8
/// und ohne die Bytes, die erst nach dem leeren Chunk kämen.
///
/// Ohne den Abbruch bei leerem Chunk würde die Schleife die unendliche
/// Keep-Alive-Folge leerer Chunks nie verlassen; der 2-s-Timeout macht
/// genau das sichtbar.
#[tokio::test(flavor = "multi_thread")]
async fn read_error_body_stops_at_empty_chunk() {
    // 40 KiB gültiger mehrbytiger Text, dann ein leerer Chunk, danach
    // weitere Bytes und schließlich ein nie endender Keep-Alive-Strom.
    let first = "ä".repeat(20 * 1024);
    assert_eq!(first.len(), 40 * 1024);
    let source = KeepAliveChunkSource {
        chunks: [
            Bytes::from(first.clone()),
            Bytes::new(),
            Bytes::from(vec![b'b'; 8 * 1024]),
        ]
        .into_iter()
        .collect(),
    };

    let result = tokio::time::timeout(Duration::from_secs(2), read_error_body(source))
        .await
        .expect("read_error_body muss beim leeren Chunk terminieren, nicht endlos weiterpollern");

    assert!(
        result.len() <= SOAP_ERROR_TEXT_LIMIT_BYTES,
        "Ergebnis muss auf höchstens 64 KiB begrenzt sein, war {} Bytes",
        result.len()
    );
    assert_eq!(
        result, first,
        "Bytes nach dem leeren Chunk dürfen nicht mehr angehängt werden"
    );
    assert!(
        !result.contains('\u{FFFD}'),
        "Ergebnis muss UTF-8-sicher sein (kein Ersatzzeichen)"
    );
}

/// XREAD-Kommando exakt nach §5: COUNT 1, BLOCK 5000, Key
/// `calc:result:<calculation_id>`, Start-ID 0-0.
#[test]
fn redis_reader_xread_args_match_the_stream_contract() {
    assert_eq!(
        xread_args(UUID),
        vec![
            "XREAD".to_string(),
            "COUNT".to_string(),
            "1".to_string(),
            "BLOCK".to_string(),
            "5000".to_string(),
            "STREAMS".to_string(),
            format!("calc:result:{UUID}"),
            "0-0".to_string(),
        ],
        "XREAD muss exakt dem Kommando aus §5 entsprechen"
    );
}

/// Die Verlaufsabfrage holt die zehn neuesten Einträge in der
/// spezifizierten Sortierung (§3/§5).
#[test]
fn db_reader_latest_query_selects_ten_newest_calculations() {
    assert!(
        LATEST_QUERY.contains("FROM calculations"),
        "LATEST_QUERY muss aus calculations lesen: {LATEST_QUERY}"
    );
    assert!(
        LATEST_QUERY.contains("ORDER BY created_at DESC, id DESC"),
        "LATEST_QUERY muss nach created_at DESC, id DESC sortieren: {LATEST_QUERY}"
    );
    assert!(
        LATEST_QUERY.contains("LIMIT 10"),
        "LATEST_QUERY muss auf zehn Einträge begrenzen: {LATEST_QUERY}"
    );
}

// ---------------------------------------------------------------------
// config::Config — Defaults und Overrides
// ---------------------------------------------------------------------

/// Leere Map → Defaults; alle sieben Felder lassen sich über ihre
/// Feldnamen als Schlüssel übersteuern.
#[test]
fn config_from_map_defaults_and_overrides() {
    let empty: HashMap<String, String> = HashMap::new();
    let defaults = match Config::from_map(&empty) {
        Ok(config) => config,
        Err(err) => panic!("leere Map hätte Defaults liefern müssen: {err}"),
    };
    assert_eq!(defaults.backend_soap_url, "http://backend:8001/ws/calculator");
    assert_eq!(defaults.redis_url, "redis://mq:6379");
    assert_eq!(defaults.database_url, "postgres://db:5432/calculations");
    assert_eq!(defaults.bind_addr, "0.0.0.0:8000");
    assert_eq!(defaults.otlp_http_addr, "http://otel-collector:4318");
    assert_eq!(defaults.otlp_grpc_addr, "0.0.0.0:4317");
    assert_eq!(defaults.collector_grpc_addr, "otel-collector:4317");

    let mut overrides: HashMap<String, String> = HashMap::new();
    overrides.insert("backend_soap_url".to_string(), "http://backend:9001/ws/calculator".to_string());
    overrides.insert("redis_url".to_string(), "redis://mq:6380".to_string());
    overrides.insert("database_url".to_string(), "postgres://db:5433/calculations".to_string());
    overrides.insert("bind_addr".to_string(), "0.0.0.0:9000".to_string());
    overrides.insert("otlp_http_addr".to_string(), "http://otel-collector:5318".to_string());
    overrides.insert("otlp_grpc_addr".to_string(), "0.0.0.0:5317".to_string());
    overrides.insert("collector_grpc_addr".to_string(), "otel-collector:5317".to_string());
    let overridden = match Config::from_map(&overrides) {
        Ok(config) => config,
        Err(err) => panic!("gültige Overrides hätten übernommen werden müssen: {err}"),
    };
    assert_eq!(overridden.backend_soap_url, "http://backend:9001/ws/calculator");
    assert_eq!(overridden.redis_url, "redis://mq:6380");
    assert_eq!(overridden.database_url, "postgres://db:5433/calculations");
    assert_eq!(overridden.bind_addr, "0.0.0.0:9000");
    assert_eq!(overridden.otlp_http_addr, "http://otel-collector:5318");
    assert_eq!(overridden.otlp_grpc_addr, "0.0.0.0:5317");
    assert_eq!(overridden.collector_grpc_addr, "otel-collector:5317");
}

/// `from_env` liest exakt die Feldnamen als Variablen. Der Test kontrolliert
/// seine Voraussetzungen selbst und räumt am Ende auf.
#[test]
fn config_from_env_reads_exact_variable_names() {
    const KEYS: [&str; 7] = [
        "backend_soap_url",
        "redis_url",
        "database_url",
        "bind_addr",
        "otlp_http_addr",
        "otlp_grpc_addr",
        "collector_grpc_addr",
    ];
    for key in KEYS {
        std::env::remove_var(key);
    }

    let defaults = match Config::from_env() {
        Ok(config) => config,
        Err(err) => panic!("from_env ohne Variablen hätte Defaults liefern müssen: {err}"),
    };
    assert_eq!(defaults.bind_addr, "0.0.0.0:8000");
    assert_eq!(defaults.backend_soap_url, "http://backend:8001/ws/calculator");

    std::env::set_var("bind_addr", "0.0.0.0:9000");
    std::env::set_var("backend_soap_url", "http://backend:9001/ws/calculator");
    let overridden = match Config::from_env() {
        Ok(config) => config,
        Err(err) => panic!("from_env hätte die Overrides übernehmen müssen: {err}"),
    };
    assert_eq!(overridden.bind_addr, "0.0.0.0:9000");
    assert_eq!(overridden.backend_soap_url, "http://backend:9001/ws/calculator");

    for key in KEYS {
        std::env::remove_var(key);
    }
}

// ---------------------------------------------------------------------
// Nachbefund Devil-Gate: Redis-Poolgröße und SOAP-Read-Timeout (§5)
// ---------------------------------------------------------------------

/// `docs/SPECS.md` §5: „Der Redis-Pool hat mindestens 32 Verbindungen."
/// Das Frontend muss die Poolgröße öffentlich ausweisen, damit sie prüfbar
/// ist; die konkrete Form (Konstante oder Funktion) gibt der Vertrag nicht
/// vor, hier gilt die Konstante `redis_reader::REDIS_POOL_SIZE`.
#[test]
fn redis_pool_size_is_at_least_32() {
    let pool_size = calc_frontend::redis_reader::REDIS_POOL_SIZE;
    assert!(
        pool_size >= 32,
        "§5 fordert mindestens 32 Redis-Verbindungen im Pool, gefunden: {pool_size}"
    );
}

/// `docs/SPECS.md` §5: Read-Timeout Frontend → Backend 2,0 s.
///
/// Der lokale Fake-SOAP-Server sendet Status (202) und Header sofort,
/// liefert den Body aber erst nach über 2 s. Der Aufruf über
/// `/api/calculate` muss deshalb nach höchstens ~3 s mit 502
/// (Transportfehler) enden – nicht erst nach dem Body-Senden und nicht
/// erfolgreich (200). `tokio::time::timeout` ist die harte Obergrenze:
/// Läuft der Aufruf länger, ist der Test rot.
#[tokio::test(flavor = "multi_thread")]
async fn calculate_soap_read_timeout_returns_502_within_three_seconds() {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    use calc_frontend::soap_client::HttpSoapClient;

    const BODY_DELAY: Duration = Duration::from_secs(5);
    const UPPER_BOUND: Duration = Duration::from_secs(3);

    let listener = TcpListener::bind("127.0.0.1:0").expect("Fake-SOAP-Server muss binden");
    let addr = listener.local_addr().unwrap();
    // Der Thread wird bewusst nicht gejoint: er schläft nach dem Body-Delay
    // weiter, der Test darf darauf nicht warten.
    let _server = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().expect("SOAP-Verbindung annehmen");
        // Request bis zum Ende der Header lesen; der Body ist hier egal.
        let mut buffer = [0u8; 4096];
        let mut received: Vec<u8> = Vec::new();
        while !received.windows(4).any(|window| window == b"\r\n\r\n") {
            match socket.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(n) => received.extend_from_slice(&buffer[..n]),
            }
        }
        // Status und Header sofort, Body erst nach dem Read-Timeout.
        socket
            .write_all(
                b"HTTP/1.1 202 Accepted\r\nContent-Type: text/xml\r\nContent-Length: 16\r\n\r\n",
            )
            .expect("SOAP-Header senden");
        socket.flush().ok();
        std::thread::sleep(BODY_DELAY);
        // Der Client hat die Verbindung nach dem Timeout fallengelassen;
        // ein Schreibfehler ist hier erwartet und wird verworfen.
        let _ = socket.write_all(b"<SOAP-Envelope/>");
    });

    let soap = Arc::new(
        HttpSoapClient::new(format!("http://{addr}/ws/calculator"))
            .expect("SOAP-Client muss sich bauen lassen"),
    );
    let reader = Arc::new(FakeResultReader {
        order: Arc::new(Mutex::new(Vec::new())),
        reads: Arc::new(Mutex::new(Vec::new())),
        mode: "ok",
        raw_error: String::new(),
    });
    let state = AppState {
        soap_client: Some(soap),
        result_reader: Some(reader),
        ..empty_state()
    };

    let response = tokio::time::timeout(
        UPPER_BOUND,
        router(state).oneshot(calculate_request(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        )),
    )
    .await
    .expect("§5: Der Read-Timeout (2 s) muss den Aufruf vor 3 s beenden")
    .unwrap();

    assert_eq!(
        response.status().as_u16(),
        502,
        "§5: Ein Read-Timeout muss als Transportfehler (502) enden"
    );
    let detail = detail_value(&body_string(response).await);
    assert!(
        detail.starts_with(SOAP_TRANSPORT_PREFIX),
        "502-Detail muss die spezifizierte Transportmeldung tragen: {detail}"
    );
}
// ---------------------------------------------------------------------
// M5: Authorization auf dem Weg zum Collector
// ---------------------------------------------------------------------

/// Nimmt einen OTLP-Request an und zeichnet den Authorization-Header auf.
async fn capture_authorization(
    AxumState(seen): AxumState<Arc<Mutex<Vec<Option<String>>>>>,
    headers: axum::http::HeaderMap,
) -> (StatusCode, &'static str) {
    seen.lock().unwrap().push(
        headers
            .get(header::AUTHORIZATION)
            .map(|value| value.to_str().unwrap().to_string()),
    );
    (StatusCode::OK, "ok")
}

/// Das Gateway reicht den Authorization-Header des Aufrufers an den
/// Forwarder weiter; ohne Header bleibt er leer.
#[tokio::test(flavor = "multi_thread")]
async fn otel_gateway_passes_caller_authorization_to_forwarder() {
    let (state, forwarder) = otel_state(200, None);
    let request = Request::builder()
        .method("POST")
        .uri("/otel/v1/traces")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, "Bearer caller-token")
        .body(Body::from("{}"))
        .unwrap();
    let response = router(state).oneshot(request).await.unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(
        *forwarder.authorizations.lock().unwrap(),
        vec![Some("Bearer caller-token".to_string())]
    );

    let (state, forwarder) = otel_state(200, None);
    let request = Request::builder()
        .method("POST")
        .uri("/otel/v1/logs")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{}"))
        .unwrap();
    let response = router(state).oneshot(request).await.unwrap();
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(*forwarder.authorizations.lock().unwrap(), vec![None]);
}

/// Der HTTP-Forwarder setzt den Authorization-Header: Aufrufer-Header hat
/// Vorrang, sonst der hinterlegte Collector-Token, sonst keiner.
#[tokio::test(flavor = "multi_thread")]
async fn http_otel_forwarder_sends_authorization_header() {
    let seen: Arc<Mutex<Vec<Option<String>>>> = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/v1/traces", post(capture_authorization))
        .with_state(seen.clone());
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("lokaler Collector-Listener");
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let forwarder = HttpOtelForwarder::new(format!("http://{addr}")).expect("Forwarder");
    let status = forwarder
        .forward_with_authorization(Signal::Traces, "application/json", b"{}", Some("Bearer caller"))
        .await
        .expect("Weiterleitung");
    assert_eq!(status, 200);

    let with_token = HttpOtelForwarder::new(format!("http://{addr}"))
        .expect("Forwarder")
        .with_collector_token("collector-token");
    assert_eq!(
        with_token
            .forward(Signal::Traces, "application/json", b"{}")
            .await
            .expect("Weiterleitung"),
        200
    );

    let plain = HttpOtelForwarder::new(format!("http://{addr}")).expect("Forwarder");
    assert_eq!(
        plain
            .forward(Signal::Traces, "application/json", b"{}")
            .await
            .expect("Weiterleitung"),
        200
    );

    assert_eq!(
        *seen.lock().unwrap(),
        vec![
            Some("Bearer caller".to_string()),
            Some("Bearer collector-token".to_string()),
            None,
        ]
    );
}
