//! TASK-88: gRPC-Client des Frontends (`calc_frontend::grpc_client`) — RED
//! gegen den Zielvertrag aus docs/SPECS.md §3 (Fehlertabelle), §4
//! (gRPC-Vertrag, Authentifizierung und Fehler) und §5 (Timeouts).
//!
//! Geprüft werden Input/Output und Fehlerfälle an der echten Schnittstelle:
//! der echte Frontend-Client spricht gegen einen lokalen Fake-gRPC-Server
//! (tonic, h2c, `calculator.v1.CalculatorService` aus proto/calculator.proto);
//! die REST-Abbildung läuft über den echten axum-Router (tower-oneshot).
//!
//! Prover-Entscheidungen, wo der Vertrag die Form offenlässt (dem Smith als
//! Implementierungsvorgabe gemeldet):
//! - `calc_frontend::grpc_client::GrpcBackendClient::new(backend_grpc_url:
//!   String) -> Result<Self, BackendError>` ist der neue Backend-Adapter und
//!   implementiert `calc_frontend::ports::BackendClient`.
//! - `ports::BackendClient` ersetzt `ports::SoapClient` mit denselben
//!   Methodensignaturen: `submit(&self, request: &SubmitCalculationRequest,
//!   traceparent: Option<&str>) -> Result<(), BackendError>` und
//!   `submit_authenticated` mit zusätzlichem Bearer-Token (`&str`).
//!   Das Request-DTO bleibt `calc_core::soap::SubmitCalculationRequest`
//!   (transportneutrale Datenstruktur; calc-core ist nicht Teil von TASK-88).
//! - `ports::BackendError` ersetzt `ports::SoapError`: `Rejected(String)`
//!   (Backend lehnt ab → REST 422) und `Transport(String)`
//!   (Transport-/Server-/Deadline-Fehler → REST 502).
//! - `api::AppState.backend_client: Option<Arc<dyn BackendClient>>` ersetzt
//!   das Feld `soap_client`.
//! - `grpc_client` exponiert die Konstanten `CONNECT_TIMEOUT` (1 s) und
//!   `READ_TIMEOUT` (2 s); der Client muss sie verwenden (SPECS §5).
//! - Fehlerabbildung im Client: gRPC `INVALID_ARGUMENT` → `Rejected` mit dem
//!   unveränderten Backend-Text; `UNAVAILABLE` und `RESOURCE_EXHAUSTED` →
//!   `Transport` mit dem unveränderten Backend-Text; Transport-, Deadline-
//!   und alle übrigen Nicht-OK-Status → `Transport`. Eine Antwort mit
//!   `status != "accepted"` oder fremder `calculation_id` ist ein
//!   Transportfehler, kein Erfolg (SPECS §4).
//! - REST-Grenze unverändert (SPECS §3): `Rejected` → 422 mit
//!   `Das Backend hat die Berechnung abgelehnt: {Text}`; `Transport` → 502
//!   mit `Der SOAP-Aufruf an das Backend ist fehlgeschlagen: {Fehlertext}`
//!   (das Wort `SOAP` bleibt aus Kompatibilitätsgründen, SPECS §4).
//! - `config::Config.backend_grpc_url` (Default `http://backend:50051`,
//!   Map-/Env-Key `backend_grpc_url`) ersetzt `backend_soap_url`; die
//!   Defaults-Prüfung steht in frontend_contract.rs.
//!
//! Der Fake-Server nutzt die generierten Typen aus `calc_backend::grpc::pb`
//! (demselben Protobuf-Vertrag); damit braucht das Testmanifest keine neue
//! Codegen-Abhängigkeit. Alle vorhandenen Dev-Deps (tonic, tokio, axum,
//! tower, http-body-util, async-trait) reichen aus.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Request};
use axum::response::Response;
use bytes::{BufMut, BytesMut};
use calc_backend::grpc::pb::calculator_service_server::{
    CalculatorService, CalculatorServiceServer,
};
use calc_backend::grpc::pb::{
    SubmitCalculationRequest as PbRequest, SubmitCalculationResponse as PbResponse,
};
use calc_core::soap::SubmitCalculationRequest;
use calc_frontend::api::{router, AppState};
use calc_frontend::grpc_client::{GrpcBackendClient, CONNECT_TIMEOUT, READ_TIMEOUT};
use calc_frontend::ports::{
    BackendClient, BackendError, RedisError, ResultReader, StreamOutcome, StreamResult,
};
use http_body_util::BodyExt;
use tokio::net::TcpListener;
use tonic::transport::server::TcpIncoming;
use tonic::transport::Server;
use tower::ServiceExt;

const TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";
const OTHER_UUID: &str = "123e4567-e89b-12d3-a456-426614174001";
const CREATED_AT: &str = "2026-12-06T12:00:00Z";
const BACKEND_BEARER: &str = "test-backend-token";

// Wörtliche Meldungen aus docs/SPECS.md §3/§4.
const REJECTED_PREFIX: &str = "Das Backend hat die Berechnung abgelehnt: ";
const TRANSPORT_PREFIX: &str = "Der SOAP-Aufruf an das Backend ist fehlgeschlagen: ";
const REJECT_TEXT: &str = "Ungültige Eingabe.";
const UNINITIALIZED_MESSAGE: &str = "Der Berechnungsdienst ist nicht initialisiert.";
const BUSY_MESSAGE: &str = "Der Berechnungsdienst ist ausgelastet; bitte später erneut versuchen.";

/// Harte Obergrenze für Deadline-Tests: Read-Timeout 2 s plus Reserve.
const DEADLINE_UPPER_BOUND: Duration = Duration::from_secs(3);

// ---------------------------------------------------------------------
// Fake-gRPC-Server (echtes tonic/h2c, deterministisches Verhalten)
// ---------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Mode {
    /// Echo der calculation_id, status="accepted".
    Accept,
    /// Echo der calculation_id, aber status="rejected".
    WrongStatus,
    /// status="accepted", aber fremde calculation_id.
    WrongId,
    InvalidArgument,
    Unavailable,
    ResourceExhausted,
    Unauthenticated,
    /// Antwortet erst nach 5 s — jenseits des Read-Timeouts von 2 s.
    Slow,
}

struct SeenCall {
    calculation_id: String,
    operand_a: String,
    operator: String,
    operand_b: String,
    authorization: Option<String>,
    traceparent: Option<String>,
}

#[derive(Clone)]
struct FakeCalc {
    mode: Mode,
    seen: Arc<Mutex<Vec<SeenCall>>>,
}

#[tonic::async_trait]
impl CalculatorService for FakeCalc {
    async fn submit_calculation(
        &self,
        request: tonic::Request<PbRequest>,
    ) -> Result<tonic::Response<PbResponse>, tonic::Status> {
        let authorization = request
            .metadata()
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let traceparent = request
            .metadata()
            .get("traceparent")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let message = request.into_inner();
        self.seen.lock().unwrap().push(SeenCall {
            calculation_id: message.calculation_id.clone(),
            operand_a: message.operand_a.clone(),
            operator: message.operator.clone(),
            operand_b: message.operand_b.clone(),
            authorization,
            traceparent,
        });
        match self.mode {
            Mode::Accept => Ok(tonic::Response::new(PbResponse {
                calculation_id: message.calculation_id,
                status: "accepted".to_string(),
            })),
            Mode::WrongStatus => Ok(tonic::Response::new(PbResponse {
                calculation_id: message.calculation_id,
                status: "rejected".to_string(),
            })),
            Mode::WrongId => Ok(tonic::Response::new(PbResponse {
                calculation_id: OTHER_UUID.to_string(),
                status: "accepted".to_string(),
            })),
            Mode::InvalidArgument => Err(tonic::Status::invalid_argument(REJECT_TEXT)),
            Mode::Unavailable => Err(tonic::Status::unavailable(UNINITIALIZED_MESSAGE)),
            Mode::ResourceExhausted => Err(tonic::Status::resource_exhausted(BUSY_MESSAGE)),
            Mode::Unauthenticated => Err(tonic::Status::unauthenticated("Der Token ist ungültig.")),
            Mode::Slow => {
                tokio::time::sleep(Duration::from_secs(5)).await;
                Ok(tonic::Response::new(PbResponse {
                    calculation_id: message.calculation_id,
                    status: "accepted".to_string(),
                }))
            }
        }
    }
}

/// Bindet den Listener vor dem Spawn; der Test verbindet sich danach.
async fn spawn_fake(mode: Mode) -> (SocketAddr, Arc<Mutex<Vec<SeenCall>>>) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("Fake-gRPC-Listener");
    let addr = listener.local_addr().expect("lokale Adresse");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let service = CalculatorServiceServer::new(FakeCalc {
        mode,
        seen: Arc::clone(&seen),
    });
    tokio::spawn(async move {
        let _ = Server::builder()
            .add_service(service)
            .serve_with_incoming(TcpIncoming::from(listener))
            .await;
    });
    (addr, seen)
}

/// Reserviert einen Port und gibt ihn frei: dort lauscht niemand.
async fn closed_port() -> SocketAddr {
    let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = probe.local_addr().unwrap();
    drop(probe);
    addr
}

/// Roher h2c-Server: beantwortet eine Anfrage mit HTTP 200, `grpc-status: 0`
/// und der übergebenen gRPC-Nachricht (die auch undekodierbar sein darf).
/// Die Connection wird in der Accept-Schleife weitergetrieben, damit
/// Flow-Control und Flush des Antwort-Streams laufen.
async fn spawn_raw_grpc_server(message: Vec<u8>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("roher h2c-Listener");
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("TCP-Verbindung");
        let mut conn = h2::server::handshake(stream).await.expect("h2-Handshake");
        while let Some(accepted) = conn.accept().await {
            let (request, mut respond) = accepted.expect("h2-Request");
            let message = message.clone();
            tokio::spawn(async move {
                let mut body = request.into_body();
                while let Some(chunk) = body.data().await {
                    let _ = chunk;
                }
                let response = http::Response::builder()
                    .status(200)
                    .header("content-type", "application/grpc")
                    .body(())
                    .expect("HTTP/2-Antwort");
                let mut send = respond
                    .send_response(response, false)
                    .expect("send_response");
                // gRPC-Length-Prefixed-Message: 1 Byte Kompression + 4 Byte Länge.
                let mut frame = BytesMut::new();
                frame.put_u8(0);
                frame.put_u32(message.len() as u32);
                frame.put_slice(&message);
                let mut payload = frame.freeze();
                send.reserve_capacity(payload.len());
                while !payload.is_empty() {
                    let mut capacity = send.capacity();
                    while capacity == 0 {
                        capacity = std::future::poll_fn(|cx| send.poll_capacity(cx))
                            .await
                            .expect("Sendestrom vorzeitig geschlossen")
                            .expect("Kapazitätspolling fehlgeschlagen");
                    }
                    let take = capacity.min(payload.len());
                    let chunk = payload.split_to(take);
                    let end_stream = payload.is_empty();
                    send.send_data(chunk, end_stream).expect("send_data");
                }
                let mut trailers = http::HeaderMap::new();
                trailers.insert("grpc-status", "0".parse().expect("grpc-status"));
                send.send_trailers(trailers).expect("send_trailers");
            });
        }
    });
    addr
}

fn submit_request() -> SubmitCalculationRequest {
    SubmitCalculationRequest {
        calculation_id: UUID.to_string(),
        operand_a: "0.1".to_string(),
        operator: "+".to_string(),
        operand_b: "0.2".to_string(),
    }
}

fn client(addr: SocketAddr) -> GrpcBackendClient {
    GrpcBackendClient::new(format!("http://{addr}")).expect("gRPC-Client muss sich bauen lassen")
}

// ---------------------------------------------------------------------
// REST-Hilfen (Fakes und exakte JSON-Verträge wie frontend_contract.rs)
// ---------------------------------------------------------------------

async fn body_string(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn detail_json(message: &str) -> String {
    format!("{{\"detail\":\"{message}\"}}")
}

fn calculate_request() -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/api/calculate")
        .header(header::CONTENT_TYPE, "application/json")
        .header("traceparent", TRACEPARENT)
        .body(Body::from(
            "{\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\"}",
        ))
        .unwrap()
}

/// Redis-Reader-Fake: protokolliert die gelesenen IDs und liefert ein festes
/// Erfolgs-Payload mit der übergebenen calculation_id.
struct FakeResultReader {
    reads: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl ResultReader for FakeResultReader {
    async fn read_result(&self, calculation_id: &str) -> Result<StreamOutcome, RedisError> {
        self.reads.lock().unwrap().push(calculation_id.to_string());
        Ok(StreamOutcome::Result(StreamResult {
            calculation_id: calculation_id.to_string(),
            operand_a: "0.1".to_string(),
            operator: "+".to_string(),
            operand_b: "0.2".to_string(),
            result: "0.3".to_string(),
            created_at: CREATED_AT.to_string(),
            traceparent: TRACEPARENT.to_string(),
        }))
    }
}

/// REST-State mit echtem gRPC-Client gegen den Fake-Server.
fn rest_state(addr: SocketAddr) -> (AppState, Arc<Mutex<Vec<String>>>) {
    let reads = Arc::new(Mutex::new(Vec::new()));
    let reader = Arc::new(FakeResultReader {
        reads: Arc::clone(&reads),
    });
    let state = AppState {
        backend_client: Some(Arc::new(client(addr))),
        result_reader: Some(reader),
        history_reader: None,
        health: None,
        otel: None,
    };
    (state, reads)
}

/// Prüft das UUIDv4-Format (Version 4, Variante 8/9/a/b).
fn assert_uuid_v4(id: &str) {
    assert_eq!(id.len(), 36, "UUID-Länge muss 36 sein, war: {id}");
    let chars: Vec<char> = id.chars().collect();
    for (index, ch) in chars.iter().enumerate() {
        match index {
            8 | 13 | 18 | 23 => assert_eq!(*ch, '-', "Bindestrich fehlt an {index}: {id}"),
            14 => assert_eq!(*ch, '4', "UUID-Version muss 4 sein: {id}"),
            19 => assert!(
                matches!(*ch, '8' | '9' | 'a' | 'b'),
                "UUID-Variante muss 8/9/a/b sein: {id}"
            ),
            _ => assert!(ch.is_ascii_hexdigit(), "kein Hexzeichen an {index}: {id}"),
        }
    }
}

// ---------------------------------------------------------------------
// Timeouts (SPECS §5): Konstanten und Verhalten
// ---------------------------------------------------------------------

/// Connect 1,0 s und Read 2,0 s sind Spezifikationswerte; der Client muss
/// mit genau diesen Konstanten arbeiten.
#[test]
fn grpc_client_pins_connect_and_read_timeouts() {
    assert_eq!(CONNECT_TIMEOUT, Duration::from_secs(1));
    assert_eq!(READ_TIMEOUT, Duration::from_secs(2));
}

/// Ein Server, der die Anfrage annimmt aber nie antwortet, darf den Aufruf
/// nicht endlos blockieren und nicht als Erfolg enden: Der Read-Timeout
/// (2 s) beendet den Aufruf vor 3 s mit einem Transportfehler.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_client_read_timeout_ends_call_as_transport_error_within_three_seconds() {
    let (addr, _seen) = spawn_fake(Mode::Slow).await;
    let outcome = tokio::time::timeout(
        DEADLINE_UPPER_BOUND,
        client(addr).submit(&submit_request(), None),
    )
    .await
    .expect("§5: Der Read-Timeout (2 s) muss den Aufruf vor 3 s beenden");
    match outcome {
        Err(BackendError::Transport(_)) => {}
        other => panic!("eine ausbleibende Antwort muss ein Transportfehler sein, war: {other:?}"),
    }
}

/// Verbindungsfehler (niemand lauscht) sind Transportfehler, kein Erfolg.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_client_connection_failure_is_transport_error_not_success() {
    let addr = closed_port().await;
    let outcome = tokio::time::timeout(
        Duration::from_secs(5),
        client(addr).submit(&submit_request(), None),
    )
    .await
    .expect("Connect-Fehler muss den Aufruf beenden");
    match outcome {
        Err(BackendError::Transport(text)) => {
            assert!(!text.is_empty(), "Transportfehler muss eine Meldung tragen");
        }
        other => panic!("Connect-Fehler muss ein Transportfehler sein, war: {other:?}"),
    }
}

// ---------------------------------------------------------------------
// Anfragevertrag: Felder, Bearer-Metadatum, traceparent, Echo (SPECS §4)
// ---------------------------------------------------------------------

/// Der authentifizierte Aufruf überträgt alle vier Felder korrekt, setzt
/// `authorization: Bearer <token>` und propagiert den traceparent. Die
/// Annahme-Antwort (Echo + accepted) ist Erfolg. Der anonyme Aufruf sendet
/// kein Authorization-Metadatum.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_client_sends_fields_bearer_and_traceparent_and_accepts_echo() {
    let (addr, seen) = spawn_fake(Mode::Accept).await;
    let client = client(addr);

    client
        .submit_authenticated(&submit_request(), Some(TRACEPARENT), BACKEND_BEARER)
        .await
        .expect("Echo mit accepted muss ein Erfolg sein");

    client
        .submit(&submit_request(), None)
        .await
        .expect("anonymer Aufruf gegen den Fake muss erfolgreich sein");

    let calls = seen.lock().unwrap();
    assert_eq!(calls.len(), 2, "genau zwei gRPC-Aufrufe erwartet");
    for call in calls.iter() {
        assert_eq!(call.calculation_id, UUID);
        assert_eq!(call.operand_a, "0.1");
        assert_eq!(call.operator, "+");
        assert_eq!(call.operand_b, "0.2");
    }
    assert_eq!(
        calls[0].authorization.as_deref(),
        Some("Bearer test-backend-token"),
        "authentifizierter Aufruf muss das Bearer-Metadatum setzen"
    );
    assert_eq!(
        calls[0].traceparent.as_deref(),
        Some(TRACEPARENT),
        "traceparent muss als Metadatum propagiert werden"
    );
    assert_eq!(
        calls[1].authorization, None,
        "anonymer Aufruf darf kein Authorization-Metadatum senden"
    );
    assert_eq!(calls[1].traceparent, None);
}

/// SPECS §4: Eine Antwort mit `status != "accepted"` oder fremder
/// `calculation_id` ist kein Erfolg, sondern ein Transportfehler.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_client_rejects_wrong_status_and_foreign_id_as_transport_error() {
    let (addr, _seen) = spawn_fake(Mode::WrongStatus).await;
    match client(addr).submit(&submit_request(), None).await {
        Err(BackendError::Transport(_)) => {}
        other => panic!("status != accepted muss ein Transportfehler sein, war: {other:?}"),
    }

    let (addr, _seen) = spawn_fake(Mode::WrongId).await;
    match client(addr).submit(&submit_request(), None).await {
        Err(BackendError::Transport(_)) => {}
        other => panic!("fremde calculation_id muss ein Transportfehler sein, war: {other:?}"),
    }
}

/// Eine Antwort mit `grpc-status: 0`, deren Nachricht sich nicht als
/// `SubmitCalculationResponse` dekodieren lässt, darf nicht als Erfolg
/// enden: Der Client meldet einen Transportfehler.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_client_undecodable_response_is_transport_error_not_success() {
    // 0xFF-Folge ist kein gültiges Protobuf (abgeschnittenes Varint/Tag).
    let addr = spawn_raw_grpc_server(vec![0xFF, 0xFF, 0xFF, 0xFF]).await;
    let outcome = tokio::time::timeout(
        Duration::from_secs(5),
        client(addr).submit(&submit_request(), None),
    )
    .await
    .expect("eine undekodierbare Antwort muss den Aufruf beenden");
    match outcome {
        Err(BackendError::Transport(_)) => {}
        other => {
            panic!("eine undekodierbare Antwort muss ein Transportfehler sein, war: {other:?}")
        }
    }
}

// ---------------------------------------------------------------------
// Fehlerabbildung im Client (SPECS §4)
// ---------------------------------------------------------------------

/// gRPC `INVALID_ARGUMENT` wird zum abgelehnten Backend-Auftrag mit dem
/// unveränderten deutschen Validierungstext.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_client_maps_invalid_argument_to_rejected_with_verbatim_text() {
    let (addr, _seen) = spawn_fake(Mode::InvalidArgument).await;
    match client(addr).submit(&submit_request(), None).await {
        Err(BackendError::Rejected(text)) => assert_eq!(
            text, REJECT_TEXT,
            "der Validierungstext muss unverändert übernommen werden"
        ),
        other => panic!("INVALID_ARGUMENT muss Rejected sein, war: {other:?}"),
    }
}

/// gRPC `UNAVAILABLE` und `RESOURCE_EXHAUSTED` sind Transportfehler mit der
/// wörtlichen Backend-Meldung (SPECS §4).
#[tokio::test(flavor = "multi_thread")]
async fn grpc_client_maps_unavailable_and_resource_exhausted_to_transport_verbatim() {
    let (addr, _seen) = spawn_fake(Mode::Unavailable).await;
    match client(addr).submit(&submit_request(), None).await {
        Err(BackendError::Transport(text)) => assert_eq!(text, UNINITIALIZED_MESSAGE),
        other => panic!("UNAVAILABLE muss ein Transportfehler sein, war: {other:?}"),
    }

    let (addr, _seen) = spawn_fake(Mode::ResourceExhausted).await;
    match client(addr).submit(&submit_request(), None).await {
        Err(BackendError::Transport(text)) => assert_eq!(text, BUSY_MESSAGE),
        other => panic!("RESOURCE_EXHAUSTED muss ein Transportfehler sein, war: {other:?}"),
    }
}

/// Auch übrige Nicht-OK-Status (hier: UNAUTHENTICATED; eine gesonderte
/// REST-Abbildung ist nicht festgelegt, SPECS §4) enden als Transportfehler,
/// nie als Erfolg.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_client_other_non_ok_status_is_transport_error_not_success() {
    let (addr, _seen) = spawn_fake(Mode::Unauthenticated).await;
    match client(addr).submit(&submit_request(), None).await {
        Err(BackendError::Transport(_)) => {}
        other => panic!("UNAUTHENTICATED muss ein Transportfehler sein, war: {other:?}"),
    }
}

// ---------------------------------------------------------------------
// REST-Grenze: unveränderte Statuscodes und Meldungen (SPECS §3/§4)
// ---------------------------------------------------------------------

/// Erfolgspfad mit echtem gRPC-Client: 200 mit den Stream-Feldern
/// bitidentisch in der verbindlichen Feldreihenfolge; die UUIDv4 wird an
/// gRPC und XREAD weitergereicht.
#[tokio::test(flavor = "multi_thread")]
async fn calculate_with_grpc_backend_success_returns_200_with_ordered_fields() {
    let (addr, seen) = spawn_fake(Mode::Accept).await;
    let (state, reads) = rest_state(addr);

    let response = router(state).oneshot(calculate_request()).await.unwrap();
    assert_eq!(response.status().as_u16(), 200);

    let calls = seen.lock().unwrap();
    assert_eq!(calls.len(), 1, "genau ein gRPC-Aufruf erwartet");
    let id = calls[0].calculation_id.clone();
    assert_uuid_v4(&id);
    assert_eq!(calls[0].operand_a, "0.1");
    assert_eq!(calls[0].operator, "+");
    assert_eq!(calls[0].operand_b, "0.2");
    assert_eq!(
        calls[0].traceparent.as_deref(),
        Some(TRACEPARENT),
        "traceparent muss bis zum gRPC-Aufruf propagiert werden"
    );
    assert_eq!(
        *reads.lock().unwrap(),
        vec![id.clone()],
        "XREAD muss exakt die vergebene calculation_id lesen"
    );

    assert_eq!(
        body_string(response).await,
        format!(
            "{{\"calculation_id\":\"{id}\",\"operand_a\":\"0.1\",\"operator\":\"+\",\"operand_b\":\"0.2\",\"result\":\"0.3\",\"created_at\":\"{CREATED_AT}\"}}"
        ),
        "Antwort muss die Stream-Felder bitidentisch in §3-Reihenfolge tragen"
    );
}

/// gRPC `INVALID_ARGUMENT` → REST 422 mit der wörtlichen Meldung
/// `Das Backend hat die Berechnung abgelehnt: {Text}`; kein XREAD.
#[tokio::test(flavor = "multi_thread")]
async fn calculate_maps_invalid_argument_to_422_with_verbatim_detail() {
    let (addr, _seen) = spawn_fake(Mode::InvalidArgument).await;
    let (state, reads) = rest_state(addr);

    let response = router(state).oneshot(calculate_request()).await.unwrap();
    assert_eq!(response.status().as_u16(), 422);
    assert_eq!(
        body_string(response).await,
        detail_json(&format!("{REJECTED_PREFIX}{REJECT_TEXT}"))
    );
    assert!(
        reads.lock().unwrap().is_empty(),
        "abgelehnte Berechnungen dürfen kein XREAD auslösen"
    );
}

/// gRPC `UNAVAILABLE`/`RESOURCE_EXHAUSTED` → REST 502 mit dem unveränderten
/// SOAP-Fehlerpräfix und der wörtlichen Backend-Meldung; kein XREAD.
#[tokio::test(flavor = "multi_thread")]
async fn calculate_maps_unavailable_and_busy_to_502_with_soap_prefix_verbatim() {
    let (addr, _seen) = spawn_fake(Mode::Unavailable).await;
    let (state, reads) = rest_state(addr);
    let response = router(state).oneshot(calculate_request()).await.unwrap();
    assert_eq!(response.status().as_u16(), 502);
    assert_eq!(
        body_string(response).await,
        detail_json(&format!("{TRANSPORT_PREFIX}{UNINITIALIZED_MESSAGE}"))
    );
    assert!(reads.lock().unwrap().is_empty());

    let (addr, _seen) = spawn_fake(Mode::ResourceExhausted).await;
    let (state, reads) = rest_state(addr);
    let response = router(state).oneshot(calculate_request()).await.unwrap();
    assert_eq!(response.status().as_u16(), 502);
    assert_eq!(
        body_string(response).await,
        detail_json(&format!("{TRANSPORT_PREFIX}{BUSY_MESSAGE}"))
    );
    assert!(reads.lock().unwrap().is_empty());
}

/// Transport- und Deadline-Fehler enden als REST 502 mit dem SOAP-Präfix,
/// nie als Erfolg; der Deadline-Fall endet vor 3 s. Kein XREAD.
#[tokio::test(flavor = "multi_thread")]
async fn calculate_transport_and_deadline_errors_return_502_not_success() {
    let addr = closed_port().await;
    let (state, reads) = rest_state(addr);
    let response = tokio::time::timeout(
        Duration::from_secs(5),
        router(state).oneshot(calculate_request()),
    )
    .await
    .expect("Connect-Fehler muss die REST-Anfrage beenden")
    .unwrap();
    assert_eq!(response.status().as_u16(), 502);
    let detail = body_string(response).await;
    assert!(
        detail.starts_with(&format!("{{\"detail\":\"{TRANSPORT_PREFIX}")),
        "502-Detail muss das spezifizierte SOAP-Präfix tragen: {detail}"
    );
    assert!(reads.lock().unwrap().is_empty());

    let (addr, _seen) = spawn_fake(Mode::Slow).await;
    let (state, reads) = rest_state(addr);
    let response = tokio::time::timeout(
        DEADLINE_UPPER_BOUND,
        router(state).oneshot(calculate_request()),
    )
    .await
    .expect("§5: Der Read-Timeout (2 s) muss die REST-Anfrage vor 3 s beenden")
    .unwrap();
    assert_eq!(
        response.status().as_u16(),
        502,
        "ein Deadline-Fehler darf nicht als Erfolg enden"
    );
    let detail = body_string(response).await;
    assert!(
        detail.starts_with(&format!("{{\"detail\":\"{TRANSPORT_PREFIX}")),
        "502-Detail muss das spezifizierte SOAP-Präfix tragen: {detail}"
    );
    assert!(reads.lock().unwrap().is_empty());
}
