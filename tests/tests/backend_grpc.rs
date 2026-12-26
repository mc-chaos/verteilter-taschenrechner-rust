//! TASK-87: gRPC-Service des Backends (`calc_backend::grpc`) — RED gegen den
//! beschlossenen Zielvertrag aus docs/SPECS.md Abschnitt 4 und ADR-0003.
//!
//! Geprüft werden Input/Output und Fehlerfälle an der echten gRPC-Schnittstelle
//! (h2c über TCP, unärer RPC `SubmitCalculation`), nicht an internen Details:
//! - der versionierte Protobuf-Vertrag `proto/calculator.proto` (AC #1),
//! - Annahme mit `status="accepted"` und Echo der `calculation_id` (AC #2),
//! - Bearer-Auth mit `typ=at+jwt`/`aud=backend`; fehlend/ungültig ergibt
//!   `UNAUTHENTICATED` (SPECS §4, §15 FR-03),
//! - Fehlerabbildung `INVALID_ARGUMENT`/`UNAVAILABLE`/`RESOURCE_EXHAUSTED`
//!   mit den wörtlichen deutschen Meldungen (AC #4),
//! - die 64-KiB-Nachrichtengrenze (65536 Bytes zulässig, 65537 abgewiesen),
//! - DB-Commit vor Redis-Publish und `owner=sub` aus dem Token (AC #3).
//!
//! Die REST-Abbildung von Transport-/Deadline-Fehlern (`Der SOAP-Aufruf an das
//! Backend ist fehlgeschlagen: …`) gehört zum Frontend-Client (TASK-88) und
//! wird hier nicht geprüft.
//!
//! Prover-Entscheidungen, wo der Vertrag die Form offenlässt (dem Smith als
//! Implementierungsvorgabe gemeldet):
//! - `calc_backend::grpc::pb` exportiert flach die generierten Typen
//!   `SubmitCalculationRequest`, `SubmitCalculationResponse` und
//!   `CalculatorServiceClient` (Standard-Codegen für `calculator.v1`).
//! - `calc_backend::grpc::GrpcState` hat die öffentlichen Felder
//!   `worker: Option<Arc<Worker>>` und `validator: Arc<TokenValidator>`.
//! - `calc_backend::grpc::serve_grpc(listener, state)` bedient den bereits
//!   gebundenen `tokio::net::TcpListener` mit h2c und dem 64-KiB-Limit; der
//!   Fehlertyp ist frei, der Test spawnt den Server und ignoriert das Ergebnis.
//! - TASK-88-Follow-up (TASK-87-Review Should-Fix #3): Zusätzlich existiert
//!   `calc_backend::grpc::serve_grpc_with_shutdown(listener, state, shutdown)`
//!   mit einem Shutdown-Future `impl Future<Output = ()> + Send + 'static`;
//!   nach dessen Auflösung endet der Serve-Future graceful (laufende
//!   Requests dürfen fertig werden), `serve_grpc` bleibt unverändert.
//! - `Config` erhält `grpc_bind_addr` (Default `0.0.0.0:50051`, Override-Key
//!   `grpc_bind_addr`); `bind_addr` bleibt der HTTP-Liveness-Port `8001`.
//! - Eine Nachricht über 64 KiB wird mit einem Nicht-OK-gRPC-Status abgewiesen
//!   (SPECS nennt keinen konkreten Code; RESOURCE_EXHAUSTED ist naheliegend).
//!   Das Limit gilt für die gRPC-Nachricht, nicht für den HTTP-Body.
//!
//! Benötigte Dev-Dependencies in tests/Cargo.toml (Manifest gehört dem Smith;
//! alle Versionen stehen bereits in tests/Cargo.lock):
//!   tonic = "=0.14.10", h2 = "=0.4.21", bytes = "=1.12.2", http = "=1.6.0"
//!
//! Fakes und Token-Fixtures sind deterministisch und aus backend_auth.rs
//! übernommen: Das JWKS wird über einen lokalen axum-HTTP-Server ausgeliefert,
//! die signierten Tokens tragen `exp` 2100 bzw. 2000. Die Segmente stehen mit
//! `<DOT>` getrennt im Quelltext (Secret-Scanner). Store und Publisher
//! protokollieren die Aufrufreihenfolge in einem gemeinsamen Log; der feste
//! Zeitstempel `CREATED_AT` macht die Weiterreiche prüfbar.
//!
//! Das Größenlimit wird über rohes HTTP/2 (h2) geprüft: Eine sonst gültige
//! Anfrage wird mit einem unbekannten Protobuf-Feld (Feld 15, Wire-Typ 2) auf
//! exakt 65536 bzw. 65537 Bytes gebracht. prost überspringt unbekannte Felder,
//! deshalb ist die Nachricht ohne Limit fachlich gültig und würde angenommen —
//! der Test ist nicht vakuös. Zugleich pinnt der rohe Aufruf den Dienstpfad
//! `/calculator.v1.CalculatorService/SubmitCalculation` und h2c ohne TLS.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::http::{header, Request};
use axum::routing::get;
use axum::Router;
use bytes::{BufMut, Bytes, BytesMut};
use calc_backend::auth::{AuthConfig, TokenValidator};
use calc_backend::config::Config;
use calc_backend::domain::ValidatedCalculation;
use calc_backend::grpc::pb::{
    CalculatorServiceClient, SubmitCalculationRequest, SubmitCalculationResponse,
};
use calc_backend::grpc::{serve_grpc, serve_grpc_with_shutdown, GrpcState};
use calc_backend::ports::{
    CalculationStore, CompletionStatus, Owner, PublishError, PublishedResult, ResultPublisher,
    StoreError, StoredCalculation,
};
use calc_backend::worker::{Worker, WorkerLimits};
use calc_core::{Decimal, Operator};
use tokio::net::{TcpListener, TcpStream};
use tonic::transport::Channel;

const ISSUER: &str = "https://localhost:8443/auth/v1/";
const AUDIENCE: &str = "backend";
const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";
const CREATED_AT: &str = "2026-12-21T00:00:00Z";
const GRPC_PATH: &str = "/calculator.v1.CalculatorService/SubmitCalculation";

const DIVISION_BY_ZERO_MESSAGE: &str = "Null ist als Divisor nicht erlaubt.";
const INVALID_OPERAND_MESSAGE: &str = "Der Operand ist keine gültige Dezimalzahl.";
const INVALID_OPERATOR_MESSAGE: &str = "Ungültiger Operator: erlaubt sind '+', '-', '*' und '/'.";
const INVALID_UUID_MESSAGE: &str = "calculation_id ist keine gültige UUID.";
const RANGE_MESSAGE: &str = "Der Betrag darf 1e12 nicht überschreiten.";
const SCALE_MESSAGE: &str = "Maximal 10 Nachkommastellen sind erlaubt.";
const BUSY_MESSAGE: &str = "Der Berechnungsdienst ist ausgelastet; bitte später erneut versuchen.";
const UNINITIALIZED_MESSAGE: &str = "Der Berechnungsdienst ist nicht initialisiert.";

// Öffentliches JWK (kid "test-key") und damit signierte Tokens (RS256).
// Kein Geheimnis: nur der öffentliche Schlüssel und fertige Test-Tokens.
const JWKS: &str = "{\"keys\":[{\"kty\":\"RSA\",\"kid\":\"test-key\",\"use\":\"sig\",\"alg\":\"RS256\",\"n\":\"0H4WYWTW17S0r8sJSMeJxzRtBL1CfBJ6ejr_cl5vlzquxaDVeHijwcv5aqQ5dUFLO_IKkhAf-o-WYhMfzzKNGxNYf0Jn_NIk7Q16oW3QoIZypfAG1JJylRL6qgiQtmv42591Y7RTmRf3ifT6obBIn7TTaPT0D7S5y9hIo3iUuT4qG4wVcad3t4LFOKbFmBi5OjF72bOY9yNF7pJlWUPEik9F5wfdy3JvVUdq83z5_C_RfHcdeUa-m8wS7SCNPTYG_Hgnl2sos7iJLx7PmmKT7AMdHkg_OwRSOov2fQa1i05Qjacdd5r__oL6XDKOqvljIniyzWHOHQQdUC6XeAzQnQ\",\"e\":\"AQAB\"}]}";
const VALID: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6InVzZXItMSIsImV4cCI6NDEwMjQ0NDgwMCwiaWF0IjoxNzAwMDAwMDAwLCJwcmVmZXJyZWRfdXNlcm5hbWUiOiJVc2VyIEVpbnMiLCJyb2xlcyI6WyJ1c2VyIl19<DOT>g-891LeT3IOvDN7Imy8u9WbGiAmSEiw8dUVjwQZLNJEZG69LpI61qHGP7AUgLG5w92UDhe8qw4pq8u9WFH3ONzpKu14M7wacoeaqPN03OwndqvV-N-oCqbhsJm4NQjUb9KzS3qHznUZTonI1GFWjazE85xHIO9_yapz90g0XBHdMiDiKfhFncJ16ZUlnbjqUVp7GdYH62kDohn0BbcdilO5dwvvZ40HvN7CRRjHl0DHWDHLDHam5sHN7CPA1718nMDSO7PDjUT3bhb9Yo5r67Z9f1qSf0YjR8R_R27GmFsU7GIkw1Amh_7yv1eVqVJwUj_NSqu4lnGwpdOq0yFfEvw";
const EXPIRED: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6InVzZXItMSIsImV4cCI6OTQ2Njg0ODAwLCJpYXQiOjE3MDAwMDAwMDAsInByZWZlcnJlZF91c2VybmFtZSI6IlVzZXIgRWlucyIsInJvbGVzIjpbInVzZXIiXX0<DOT>ZRRLC-tnAvHxajg1-zInafW-8l2YMU-JbTT_Q4InqKhn9gxjo1BUadqYaRhH1xmKWJg4ndB6KNLEsTGAGV_r4VE7DtVrayIRLf5xX1m-Uxq0wFqtZBVHp3ZPHewLV23TIDdoowGluQlEKBWC5oCbUL6v-vFnvJj8zCVYrEccmNO-qjnsA2AquLF05wXoD8dcHaDqUNZL7NcyRZZmOxnrfE6G7HqzW_hcTLyy9VgWNZ94O6SclDbH2gEUGNQJXyIcM515edVBAfhw1NRfrZGaSDIZr0cLu1HvcvUEfQQNXyB9C7anhA9Q8vg9jgxSJgxMb-1qEK2JszDWZvpvMg0iqA";
const WRONG_AUD: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiZnJvbnRlbmQiLCJzdWIiOiJ1c2VyLTEiLCJleHAiOjQxMDI0NDQ4MDAsImlhdCI6MTcwMDAwMDAwMCwicHJlZmVycmVkX3VzZXJuYW1lIjoiVXNlciBFaW5zIiwicm9sZXMiOlsidXNlciJdfQ<DOT>w2vrVR5YE5wlTJ8QOUGh9MqoJ-RhEvSMbNwTJXHaMzyPK1aWHUD1JF7N887W7EVSITIM1rtnc34epGBG_R6zbH5KKG3fv81taR1X5r7XA62gbyjhj5_54Qhu7kxiJVTcB6LYEFB6TbKZKY0B4LXaEcRDLU3RLKkvijCDkuWxCDuODTn2KCQKR92JHmipJyff3Eit1AHI_nwkP6TYTGxadX6yuFgkix2zr-enlhV_9P2_Y4G-mEGxIO6zxbfKMsk2PPO3K1iy54W3M21BKYscV1ykUW__EEaWqvT9Sjo8rhffAeU0tbmxPL3OqHner-p8Xu_fq3o85DIXaaqLCWu-Jg";
const WRONG_ISS: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2V2aWwuZXhhbXBsZS9hdXRoL3YxLyIsImF1ZCI6ImJhY2tlbmQiLCJzdWIiOiJ1c2VyLTEiLCJleHAiOjQxMDI0NDQ4MDAsImlhdCI6MTcwMDAwMDAwMCwicHJlZmVycmVkX3VzZXJuYW1lIjoiVXNlciBFaW5zIiwicm9sZXMiOlsidXNlciJdfQ<DOT>WGfzS2Yazvd4WbL4SQPLJn8hrHkyUC3SGzNJDzRLWgaZsF_WwOoCW52H4wRinr-NB8BlLbpQgQGFr1Kmd_uOMdtoC08wsNZQoP9KREAKP6rwBlTG6s7Fj3b5GyT_F1i3pvurCOY_iKSZmz_w2xOx9wYAN_yW4mjoldXjP5H6oaWCob4ytF1FJkaPzHlUTH4tzHCBgdtGswEQMa_0VUbbXVRW0DItiypwVAEgPB6nMwgJX2K-vTo-Fxe2svLkSIwXwtaw2riVBc4xI5Pyv-iPdecTzVJcmuI4_2Ed7UP6FoCOFOLTa6yGHp1urtBG38h9E-dBLMS5Fm6e0_nrKneHcQ";
const ID_TOKEN: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6InVzZXItMSIsImV4cCI6NDEwMjQ0NDgwMH0<DOT>k-ArZ16nNGSC2uv38vCJ8zhkKnbwZy15Ke3Px_QjqxMLma1MU5nEyo3Jk2pAeZb0ocQPEzhAdUx5xEQ_Wx-C8G5UGvbGWvdDualNqhjoUPqeHlmVvIP4JEl8gEwOIzC-R7T1gEJJNQaQ-7G0xGsS2cnoxourFzmHZiks706Yr6GRCtLWiIV0cp9LHhAUTZLxrEmM57N0pdwTSKGy3JmjVXNyDVLX187WiizbsXmtYowljzYWAlVUHpVFghcF7TCYCD1k94YGipcYxsL7z20OEFjkA206YVdcqis03Qe71lAFGvHN6JjocGMZA4CWfgcSReteNwq3IpMYhPDlPsCnxA";

/// Fügt ein Test-JWT aus seinen drei Segmenten zusammen.
fn jwt(raw: &str) -> String {
    raw.replace("<DOT>", ".")
}

/// Der Protobuf-Vertrag aus docs/SPECS.md Abschnitt 4 (wörtlich).
const EXPECTED_PROTO: &str = r#"syntax = "proto3";

package calculator.v1;

service CalculatorService {
  rpc SubmitCalculation(SubmitCalculationRequest)
      returns (SubmitCalculationResponse);
}

message SubmitCalculationRequest {
  string calculation_id = 1;
  string operand_a = 2;
  string operator = 3;
  string operand_b = 4;
}

message SubmitCalculationResponse {
  string calculation_id = 1;
  string status = 2;
}
"#;

/// Normalisiert Proto-Text: Zeilenkommentare entfernen, Whitespace kollabieren.
fn normalize_proto(src: &str) -> String {
    src.lines()
        .map(|line| match line.find("//") {
            Some(pos) => &line[..pos],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------------------------------------------------------------------
// JWKS-Server und Validator (Fixtures wie backend_auth.rs)
// ---------------------------------------------------------------------

/// Startet einen lokalen JWKS-Endpunkt und liefert dessen URL.
async fn start_jwks_server() -> String {
    let app = Router::new().route(
        "/jwks.json",
        get(|| async { ([(header::CONTENT_TYPE, "application/json")], JWKS) }),
    );
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("lokaler JWKS-Listener");
    let addr = listener.local_addr().expect("lokale Adresse");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{addr}/jwks.json")
}

async fn validator() -> Arc<TokenValidator> {
    let jwks_url = start_jwks_server().await;
    let config = AuthConfig::new(ISSUER, jwks_url, AUDIENCE);
    Arc::new(TokenValidator::new(config, None).expect("TokenValidator"))
}

// ---------------------------------------------------------------------
// Deterministische Fakes mit Aufrufreihenfolge-Protokoll
// ---------------------------------------------------------------------

struct RecordingStore {
    order: Arc<Mutex<Vec<String>>>,
    inserted: Mutex<Vec<StoredCalculation>>,
    owned: Mutex<Vec<(Owner, CompletionStatus)>>,
}

impl RecordingStore {
    fn new(order: Arc<Mutex<Vec<String>>>) -> Self {
        Self {
            order,
            inserted: Mutex::new(Vec::new()),
            owned: Mutex::new(Vec::new()),
        }
    }
}

fn stored_from(calc: &ValidatedCalculation, result: &Decimal) -> StoredCalculation {
    let operator = match calc.operator() {
        Operator::Add => "+",
        Operator::Sub => "-",
        Operator::Mul => "*",
        Operator::Div => "/",
    };
    StoredCalculation {
        calculation_id: calc.calculation_id().to_string(),
        operand_a: calc.operand_a().to_canonical_string(),
        operator: operator.to_string(),
        operand_b: calc.operand_b().to_canonical_string(),
        result: result.to_canonical_string(),
        created_at: CREATED_AT.to_string(),
    }
}

#[async_trait]
impl CalculationStore for RecordingStore {
    async fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError> {
        self.order.lock().unwrap().push("store".to_string());
        let stored = stored_from(calc, result);
        self.inserted.lock().unwrap().push(stored.clone());
        Ok(stored)
    }

    async fn insert_owned(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
        owner: &Owner,
        status: CompletionStatus,
    ) -> Result<StoredCalculation, StoreError> {
        self.order.lock().unwrap().push("store".to_string());
        self.owned.lock().unwrap().push((owner.clone(), status));
        let stored = stored_from(calc, result);
        self.inserted.lock().unwrap().push(stored.clone());
        Ok(stored)
    }

    async fn set_status(
        &self,
        calculation_id: &str,
        status: CompletionStatus,
    ) -> Result<(), StoreError> {
        self.order
            .lock()
            .unwrap()
            .push(format!("set_status:{calculation_id}:{status:?}"));
        Ok(())
    }
}

struct RecordingPublisher {
    order: Arc<Mutex<Vec<String>>>,
    published: Mutex<Vec<PublishedResult>>,
}

impl RecordingPublisher {
    fn new(order: Arc<Mutex<Vec<String>>>) -> Self {
        Self {
            order,
            published: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl ResultPublisher for RecordingPublisher {
    async fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError> {
        self.order
            .lock()
            .unwrap()
            .push("publish_result".to_string());
        self.published.lock().unwrap().push(entry.clone());
        Ok(())
    }

    async fn publish_error(
        &self,
        calculation_id: &str,
        _traceparent: Option<&str>,
    ) -> Result<(), PublishError> {
        self.order
            .lock()
            .unwrap()
            .push(format!("publish_error:{calculation_id}"));
        Ok(())
    }
}

/// Baut Worker und Fakes mit gemeinsamem Reihenfolge-Protokoll.
fn worker_with_fakes(
    limits: WorkerLimits,
) -> (
    Arc<Worker>,
    Arc<RecordingStore>,
    Arc<RecordingPublisher>,
    Arc<Mutex<Vec<String>>>,
) {
    let order = Arc::new(Mutex::new(Vec::new()));
    let store = Arc::new(RecordingStore::new(Arc::clone(&order)));
    let publisher = Arc::new(RecordingPublisher::new(Arc::clone(&order)));
    let worker = Arc::new(Worker::new(
        Arc::clone(&store),
        Arc::clone(&publisher),
        limits,
    ));
    (worker, store, publisher, order)
}

/// Startet den gRPC-Server auf einem freien Loopback-Port und liefert die
/// Adresse. Der Listener ist vor dem Spawn gebunden; der Test verbindet sich
/// erst nach dem Bind.
async fn spawn_server(worker: Option<Arc<Worker>>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("gRPC-Listener");
    let addr = listener.local_addr().expect("lokale Adresse");
    let state = GrpcState {
        worker,
        validator: validator().await,
    };
    tokio::spawn(async move {
        let _ = serve_grpc(listener, state).await;
    });
    addr
}

// ---------------------------------------------------------------------
// gRPC-Client-Hilfen
// ---------------------------------------------------------------------

/// Verbindet den Client; kurze Wiederholung, falls der Server-Task noch
/// nicht acceptiert. Kein stiller Fallback: nach 100 Versuchen wird panict.
async fn connect(addr: SocketAddr) -> CalculatorServiceClient<Channel> {
    let mut attempt = 0;
    loop {
        match CalculatorServiceClient::connect(format!("http://{addr}")).await {
            Ok(client) => return client,
            Err(err) => {
                attempt += 1;
                if attempt >= 100 {
                    panic!("gRPC-Verbindung zu {addr} scheitert dauerhaft: {err}");
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    }
}

fn request(operand_a: &str, operator: &str, operand_b: &str) -> SubmitCalculationRequest {
    SubmitCalculationRequest {
        calculation_id: UUID.to_string(),
        operand_a: operand_a.to_string(),
        operator: operator.to_string(),
        operand_b: operand_b.to_string(),
    }
}

/// Reicht eine Anfrage mit optionalem Bearer-Header ein.
async fn submit(
    addr: SocketAddr,
    message: SubmitCalculationRequest,
    bearer: Option<&str>,
) -> Result<SubmitCalculationResponse, tonic::Status> {
    let mut client = connect(addr).await;
    let mut req = tonic::Request::new(message);
    if let Some(value) = bearer {
        req.metadata_mut()
            .insert("authorization", value.parse().expect("Authorization-Metadatum"));
    }
    client.submit_calculation(req).await.map(|r| r.into_inner())
}

/// Erwartet einen Fehler mit exakt diesem gRPC-Status und dieser Meldung.
async fn submit_err(
    addr: SocketAddr,
    message: SubmitCalculationRequest,
    bearer: Option<&str>,
    code: tonic::Code,
    expected_message: &str,
    label: &str,
) {
    match submit(addr, message, bearer).await {
        Err(status) => {
            assert_eq!(status.code(), code, "{label}: falscher gRPC-Status");
            assert_eq!(
                status.message(),
                expected_message,
                "{label}: Meldung muss wörtlich dem Vertrag entsprechen"
            );
        }
        Ok(response) => panic!(
            "{label} hätte abgelehnt werden müssen, wurde aber angenommen: {response:?}"
        ),
    }
}

/// Wartet, bis der Worker das Ergebnis veröffentlicht hat (max. 5 s).
async fn wait_for_publish(order: &Arc<Mutex<Vec<String>>>) {
    for _ in 0..500 {
        if order
            .lock()
            .unwrap()
            .iter()
            .any(|event| event == "publish_result")
        {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("publish_result blieb aus; Reihenfolge-Log: {:?}", order.lock().unwrap());
}

// ---------------------------------------------------------------------
// Rohes HTTP/2 (h2c) für die Nachrichtengrenze und den Dienstpfad
// ---------------------------------------------------------------------

/// Kodiert ein Protobuf-String-Feld (Tag bereits mit Wire-Typ 2).
fn pb_string_field(tag: u8, value: &str) -> Vec<u8> {
    let mut out = vec![tag];
    out.extend(varint(value.len()));
    out.extend_from_slice(value.as_bytes());
    out
}

fn varint(mut value: usize) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            return out;
        }
    }
}

/// Gültige Anfrage (0.1 + 0.2), aufgefüllt auf exakt `total_len` Bytes durch
/// ein unbekanntes Feld 15 (Wire-Typ 2). prost überspringt unbekannte Felder;
/// ohne Größenlimit wäre die Nachricht fachlich gültig und würde angenommen.
fn padded_request(total_len: usize) -> Vec<u8> {
    let mut base = Vec::new();
    base.extend(pb_string_field(0x0A, UUID)); // Feld 1: calculation_id
    base.extend(pb_string_field(0x12, "0.1")); // Feld 2: operand_a
    base.extend(pb_string_field(0x1A, "+")); // Feld 3: operator
    base.extend(pb_string_field(0x22, "0.2")); // Feld 4: operand_b
    let filler_len = total_len - base.len() - 1 - 3;
    assert_eq!(
        varint(filler_len).len(),
        3,
        "Füll-Länge muss ein 3-Byte-Varint brauchen"
    );
    let mut msg = base;
    msg.push(0x7A); // Feld 15, Wire-Typ 2
    msg.extend(varint(filler_len));
    msg.extend(std::iter::repeat(b'x').take(filler_len));
    assert_eq!(msg.len(), total_len, "Konstruktionsfehler: Nachrichtenlänge");
    msg
}

fn grpc_status(headers: &http::HeaderMap) -> Option<u16> {
    let value = headers.get("grpc-status")?;
    Some(
        value
            .to_str()
            .expect("grpc-status ist kein ASCII")
            .parse::<u16>()
            .expect("grpc-status ist keine Zahl"),
    )
}

/// Sendet die rohe gRPC-Nachricht über h2c an den festen Dienstpfad und
/// liefert den gRPC-Status aus Headern oder Trailern. HTTP/2-Flow-Control
/// wird eingehalten (Kapazität abwarten, dann in Blöcken senden).
async fn raw_submit(addr: SocketAddr, message: &[u8], bearer: Option<&str>) -> u16 {
    let (mut client, connection) = {
        let mut attempt = 0;
        loop {
            let tcp = TcpStream::connect(addr).await.expect("TCP-Verbindung");
            match h2::client::Builder::new().handshake::<_, Bytes>(tcp).await {
                Ok(pair) => break pair,
                Err(err) => {
                    attempt += 1;
                    if attempt >= 100 {
                        panic!("h2c-Handshake mit {addr} scheitert dauerhaft: {err}");
                    }
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            }
        }
    };
    tokio::spawn(async move {
        let _ = connection.await;
    });

    let mut builder = Request::builder()
        .method("POST")
        .uri(format!("http://{addr}{GRPC_PATH}"))
        .header("content-type", "application/grpc")
        .header("te", "trailers");
    if let Some(value) = bearer {
        builder = builder.header("authorization", value);
    }
    let request = builder.body(()).expect("HTTP/2-Request");

    let (response, mut send_stream) = client.send_request(request, false).expect("send_request");

    // gRPC-Length-Prefixed-Message: 1 Byte Kompression + 4 Byte Länge.
    let mut frame = BytesMut::new();
    frame.put_u8(0);
    frame.put_u32(message.len() as u32);
    frame.put_slice(message);
    let mut payload = frame.freeze();
    // h2 vergibt Kapazität nur an Streams, die sie reserviert haben;
    // die Reservierung wird beim Senden automatisch abgebaut.
    send_stream.reserve_capacity(payload.len());
    while !payload.is_empty() {
        let mut capacity = send_stream.capacity();
        while capacity == 0 {
            capacity = std::future::poll_fn(|cx| send_stream.poll_capacity(cx))
                .await
                .expect("HTTP/2-Sendestrom vorzeitig geschlossen")
                .expect("HTTP/2-Kapazitätspolling fehlgeschlagen");
        }
        let take = capacity.min(payload.len());
        let chunk = payload.split_to(take);
        let end_stream = payload.is_empty();
        send_stream.send_data(chunk, end_stream).expect("send_data");
    }

    let response = response.await.expect("HTTP/2-Antwort");
    let (parts, mut body) = response.into_parts();
    assert_eq!(
        parts.status.as_u16(),
        200,
        "gRPC über h2c antwortet mit HTTP 200 (Fehler als gRPC-Status)"
    );
    if let Some(status) = grpc_status(&parts.headers) {
        return status; // Trailers-Only-Antwort
    }
    while let Some(chunk) = body.data().await {
        chunk.expect("gRPC-Body");
    }
    let trailers = body.trailers().await.expect("HTTP/2-Trailer");
    grpc_status(&trailers.unwrap_or_default()).expect("grpc-status fehlt in Headern und Trailern")
}

// ---------------------------------------------------------------------
// AC #1: Protobuf-Vertrag ist versioniert und entspricht SPECS §4
// ---------------------------------------------------------------------

/// `proto/calculator.proto` existiert im Repository und entspricht Paket,
/// Dienst, RPC und Feldnummern aus docs/SPECS.md Abschnitt 4.
#[test]
fn proto_contract_is_versioned_and_matches_specs_section_4() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../proto/calculator.proto");
    let content = std::fs::read_to_string(path).unwrap_or_else(|err| {
        panic!("proto/calculator.proto fehlt oder ist nicht lesbar ({path}): {err}")
    });
    assert_eq!(
        normalize_proto(&content),
        normalize_proto(EXPECTED_PROTO),
        "proto/calculator.proto muss dem Vertrag aus SPECS §4 entsprechen"
    );
}

// ---------------------------------------------------------------------
// AC #2/#3: Annahme, Echo, DB-Commit vor Redis-Publish, owner=sub
// ---------------------------------------------------------------------

/// Gültige Anfrage mit Bearer-Token (typ=at+jwt, aud=backend) wird sofort
/// angenommen: Echo der calculation_id, status="accepted". Danach verarbeitet
/// der Worker in der Reihenfolge Store vor Publish; Eigentümer ist der
/// Token-Sub, das Ergebnis ist kanonisch "0.3".
#[tokio::test(flavor = "multi_thread")]
async fn submit_with_valid_bearer_returns_accepted_and_stores_before_publish() {
    let (worker, store, publisher, order) = worker_with_fakes(WorkerLimits::default());
    let addr = spawn_server(Some(Arc::clone(&worker))).await;

    let response = submit(
        addr,
        request("0.1", "+", "0.2"),
        Some(&format!("Bearer {}", jwt(VALID))),
    )
    .await
    .expect("gültige Anfrage hätte angenommen werden müssen");
    assert_eq!(response.calculation_id, UUID, "calculation_id muss geechoot werden");
    assert_eq!(response.status, "accepted", "Annahme-Status muss accepted sein");

    wait_for_publish(&order).await;
    worker.shutdown().await;

    assert_eq!(
        *order.lock().unwrap(),
        vec!["store".to_string(), "publish_result".to_string()],
        "DB-Commit muss vor der Redis-Publikation liegen (SPECS §5)"
    );
    assert_eq!(
        *store.owned.lock().unwrap(),
        vec![(
            Owner {
                sub: "user-1".to_string(),
                name: "User Eins".to_string(),
                is_admin: false,
            },
            CompletionStatus::Done,
        )],
        "Eigentümer muss aus dem Token-Sub stammen (FR-03)"
    );
    let published = publisher.published.lock().unwrap();
    assert_eq!(published.len(), 1);
    assert_eq!(published[0].calculation_id, UUID);
    assert_eq!(published[0].result, "0.3");
    assert_eq!(published[0].created_at, CREATED_AT);
}

// ---------------------------------------------------------------------
// Authentifizierung: fehlend/ungültig → UNAUTHENTICATED
// ---------------------------------------------------------------------

/// Fehlender oder ungültiger Bearer-Token ergibt UNAUTHENTICATED; nichts wird
/// gespeichert oder veröffentlicht.
#[tokio::test(flavor = "multi_thread")]
async fn missing_or_invalid_bearer_yields_unauthenticated_without_processing() {
    let (worker, _store, _publisher, order) = worker_with_fakes(WorkerLimits::default());
    let addr = spawn_server(Some(Arc::clone(&worker))).await;

    let cases: Vec<(&str, Option<String>)> = vec![
        ("fehlender Authorization-Header", None),
        ("fremdes Schema", Some("Basic YWJj".to_string())),
        ("leeres Bearer-Token", Some("Bearer ".to_string())),
        ("kein JWT", Some("Bearer nicht-ein-jwt".to_string())),
        ("abgelaufen", Some(format!("Bearer {}", jwt(EXPIRED)))),
        ("falsche Audience", Some(format!("Bearer {}", jwt(WRONG_AUD)))),
        ("falscher Issuer", Some(format!("Bearer {}", jwt(WRONG_ISS)))),
        ("id_token als Bearer", Some(format!("Bearer {}", jwt(ID_TOKEN)))),
    ];

    for (label, authorization) in cases {
        let status = submit(addr, request("0.1", "+", "0.2"), authorization.as_deref())
            .await
            .expect_err(&format!("{label} hätte UNAUTHENTICATED liefern müssen"));
        assert_eq!(
            status.code(),
            tonic::Code::Unauthenticated,
            "{label}: falscher gRPC-Status"
        );
    }

    worker.shutdown().await;
    assert!(
        order.lock().unwrap().is_empty(),
        "ohne gültiges Token darf nichts verarbeitet werden: {:?}",
        order.lock().unwrap()
    );
}

// ---------------------------------------------------------------------
// AC #4: Fehlerabbildung mit wörtlichen deutschen Meldungen
// ---------------------------------------------------------------------

/// Validierungs- und Strukturfehler ergeben INVALID_ARGUMENT mit dem
/// wörtlichen Validierungstext; abgewiesene Eingaben erzeugen keinen
/// Datenbankeintrag (SPECS §2).
#[tokio::test(flavor = "multi_thread")]
async fn validation_errors_map_to_invalid_argument_with_verbatim_messages() {
    let (worker, _store, _publisher, order) = worker_with_fakes(WorkerLimits::default());
    let addr = spawn_server(Some(Arc::clone(&worker))).await;
    let bearer = format!("Bearer {}", jwt(VALID));

    let cases = [
        (
            "Division durch Null",
            request("1", "/", "0"),
            DIVISION_BY_ZERO_MESSAGE,
        ),
        (
            "ungültiger Operand",
            request("abc", "+", "0.2"),
            INVALID_OPERAND_MESSAGE,
        ),
        (
            "ungültiger Operator",
            request("0.1", "%", "0.2"),
            INVALID_OPERATOR_MESSAGE,
        ),
        (
            "Bereichsüberschreitung",
            request("10000000000001", "+", "0"),
            RANGE_MESSAGE,
        ),
        (
            "mehr als zehn Nachkommastellen",
            request("0.12345678901", "+", "0"),
            SCALE_MESSAGE,
        ),
    ];

    for (label, message, expected) in cases {
        submit_err(
            addr,
            message,
            Some(&bearer),
            tonic::Code::InvalidArgument,
            expected,
            label,
        )
        .await;
    }

    worker.shutdown().await;
    assert!(
        order.lock().unwrap().is_empty(),
        "abgewiesene Eingaben dürfen keinen Datenbankeintrag erzeugen"
    );
}

/// Eine Nicht-UUID als `calculation_id` ist ein Strukturfehler: Trotz gültigem
/// Token, vorhandenem Worker und gültigen Operanden (1 + 2) muss der gRPC-Pfad
/// mit INVALID_ARGUMENT und der wörtlichen Meldung aus dem SOAP-Pfad
/// (calc-core, `MSG_INVALID_UUID`) ablehnen. Die Anfrage darf weder als
/// accepted bestätigt noch an den Worker veröffentlicht werden (SPECS §4/§5;
/// die UUID wird vor der Verwendung als Redis-Key validiert).
#[tokio::test(flavor = "multi_thread")]
async fn non_uuid_calculation_id_yields_invalid_argument_without_processing() {
    let (worker, _store, _publisher, order) = worker_with_fakes(WorkerLimits::default());
    let addr = spawn_server(Some(Arc::clone(&worker))).await;

    let mut message = request("1", "+", "2");
    message.calculation_id = "keine-uuid".to_string();

    submit_err(
        addr,
        message,
        Some(&format!("Bearer {}", jwt(VALID))),
        tonic::Code::InvalidArgument,
        INVALID_UUID_MESSAGE,
        "Nicht-UUID als calculation_id",
    )
    .await;

    worker.shutdown().await;
    assert!(
        order.lock().unwrap().is_empty(),
        "eine Nicht-UUID darf nicht an den Worker veröffentlicht werden: {:?}",
        order.lock().unwrap()
    );
}

/// Worker nicht initialisiert → UNAVAILABLE mit wörtlicher Meldung.
#[tokio::test(flavor = "multi_thread")]
async fn uninitialized_worker_yields_unavailable_with_verbatim_message() {
    let addr = spawn_server(None).await;
    submit_err(
        addr,
        request("0.1", "+", "0.2"),
        Some(&format!("Bearer {}", jwt(VALID))),
        tonic::Code::Unavailable,
        UNINITIALIZED_MESSAGE,
        "nicht initialisierter Worker",
    )
    .await;
}

/// Erschöpftes Pending-Limit → RESOURCE_EXHAUSTED mit wörtlicher Meldung;
/// der Auftrag wird nicht verarbeitet.
#[tokio::test(flavor = "multi_thread")]
async fn exhausted_pending_limit_yields_resource_exhausted_with_verbatim_message() {
    let (worker, _store, _publisher, order) = worker_with_fakes(WorkerLimits {
        max_concurrency: 1,
        max_pending: 1,
    });
    let addr = spawn_server(Some(Arc::clone(&worker))).await;

    // Ein gehaltener Permit belegt den einzigen Pending-Platz.
    let _held = match worker.try_reserve() {
        Ok(permit) => permit,
        Err(_) => panic!("Test-Permit hätte erteilt werden müssen"),
    };

    submit_err(
        addr,
        request("0.1", "+", "0.2"),
        Some(&format!("Bearer {}", jwt(VALID))),
        tonic::Code::ResourceExhausted,
        BUSY_MESSAGE,
        "erschöpftes Pending-Limit",
    )
    .await;

    assert!(
        order.lock().unwrap().is_empty(),
        "bei erschöpftem Pending-Limit darf nichts verarbeitet werden"
    );
}

// ---------------------------------------------------------------------
// 64-KiB-Nachrichtengrenze (rohes h2c, exakte Byte-Grenze)
// ---------------------------------------------------------------------

/// Eine gRPC-Nachricht mit 65537 Bytes wird abgewiesen (Nicht-OK-Status),
/// ohne verarbeitet zu werden; der Server bleibt danach funktionsfähig.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_message_over_64_kib_is_rejected_without_processing() {
    let (worker, _store, _publisher, order) = worker_with_fakes(WorkerLimits::default());
    let addr = spawn_server(Some(Arc::clone(&worker))).await;
    let bearer = format!("Bearer {}", jwt(VALID));

    let status = tokio::time::timeout(
        Duration::from_secs(15),
        raw_submit(addr, &padded_request(65537), Some(&bearer)),
    )
    .await
    .expect("Timeout beim oversize Request");
    assert_ne!(
        status, 0,
        "eine Nachricht über 64 KiB darf nicht angenommen werden"
    );
    assert!(
        order.lock().unwrap().is_empty(),
        "eine abgewiesene Oversize-Nachricht darf nichts verarbeiten"
    );

    // Der Server überlebt die Abweisung und nimmt weiter gültige Aufträge an.
    let response = submit(addr, request("0.1", "+", "0.2"), Some(&bearer))
        .await
        .expect("nach der Oversize-Abweisung muss der Server weiter annehmen");
    assert_eq!(response.status, "accepted");
    wait_for_publish(&order).await;
    worker.shutdown().await;
}

/// Eine gRPC-Nachricht mit exakt 65536 Bytes (64 KiB) ist noch zulässig und
/// wird angenommen; unbekannte Felder ändern die fachliche Gültigkeit nicht.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_message_of_exactly_64_kib_is_accepted() {
    let (worker, _store, _publisher, order) = worker_with_fakes(WorkerLimits::default());
    let addr = spawn_server(Some(Arc::clone(&worker))).await;
    let bearer = format!("Bearer {}", jwt(VALID));

    let status = tokio::time::timeout(
        Duration::from_secs(15),
        raw_submit(addr, &padded_request(65536), Some(&bearer)),
    )
    .await
    .expect("Timeout beim 64-KiB-Request");
    assert_eq!(
        status, 0,
        "eine Nachricht mit exakt 64 KiB muss angenommen werden"
    );

    wait_for_publish(&order).await;
    worker.shutdown().await;
    assert_eq!(
        *order.lock().unwrap(),
        vec!["store".to_string(), "publish_result".to_string()],
        "auch die Grenz-Nachricht wird in der Reihenfolge Store vor Publish verarbeitet"
    );
}

// ---------------------------------------------------------------------
// Ports: gRPC 50051, HTTP-Liveness 8001 (SPECS §4/§6)
// ---------------------------------------------------------------------

/// Der gRPC-Server bindet standardmäßig an Port 50051; `/healthz` bleibt ein
/// HTTP-Endpunkt auf Port 8001. Beide Bind-Adressen sind konfigurierbar.
#[test]
fn config_defaults_grpc_port_50051_and_health_http_port_8001() {
    let empty: HashMap<String, String> = HashMap::new();
    let defaults = Config::from_map(&empty).expect("leere Map liefert Defaults");
    assert_eq!(
        defaults.grpc_bind_addr, "0.0.0.0:50051",
        "gRPC-Port muss 50051 sein (SPECS §4)"
    );
    assert_eq!(
        defaults.bind_addr, "0.0.0.0:8001",
        "HTTP-Liveness muss auf Port 8001 bleiben (SPECS §4/§6)"
    );

    let mut overrides: HashMap<String, String> = HashMap::new();
    overrides.insert("grpc_bind_addr".to_string(), "127.0.0.1:50099".to_string());
    let overridden = Config::from_map(&overrides).expect("gültiger Override");
    assert_eq!(overridden.grpc_bind_addr, "127.0.0.1:50099");
}

// ---------------------------------------------------------------------
// TASK-88-Follow-up (TASK-87-Review Should-Fix #3): Graceful Shutdown
// ---------------------------------------------------------------------

/// Erwartete API (Prover-Entscheidung, im Testkopf dokumentiert):
/// `calc_backend::grpc::serve_grpc_with_shutdown(listener, state, shutdown)`
/// mit `shutdown: impl Future<Output = ()> + Send + 'static`; Rückgabe wie
/// `serve_grpc` (`Result<(), tonic::transport::Error>`). `serve_grpc` bleibt
/// unverändert bestehen.
///
/// Der Server nimmt vor dem Signal einen Auftrag an. Löst das Shutdown-
/// Future aus, muss der Serve-Future innerhalb von 5 s mit `Ok(())` enden.
/// Ohne graceful Shutdown läuft der Serve-Future endlos weiter — der
/// Timeout macht genau das sichtbar (kein vakuöser Check).
#[tokio::test(flavor = "multi_thread")]
async fn serve_grpc_with_shutdown_ends_serving_after_signal() {
    let (worker, _store, _publisher, order) = worker_with_fakes(WorkerLimits::default());
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("gRPC-Listener");
    let addr = listener.local_addr().expect("lokale Adresse");
    let state = GrpcState {
        worker: Some(Arc::clone(&worker)),
        validator: validator().await,
    };
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(async move {
        serve_grpc_with_shutdown(listener, state, async move {
            let _ = shutdown_rx.await;
        })
        .await
    });

    // Vor dem Signal funktioniert der Server ganz normal.
    let response = submit(
        addr,
        request("0.1", "+", "0.2"),
        Some(&format!("Bearer {}", jwt(VALID))),
    )
    .await
    .expect("gültige Anfrage vor dem Shutdown hätte angenommen werden müssen");
    assert_eq!(response.status, "accepted");
    wait_for_publish(&order).await;

    shutdown_tx.send(()).expect("Shutdown-Signal muss sendbar sein");
    let outcome = tokio::time::timeout(Duration::from_secs(5), server)
        .await
        .expect("Serve-Future muss nach dem Shutdown-Signal innerhalb von 5 s enden");
    match outcome {
        Ok(Ok(())) => {}
        Ok(Err(err)) => panic!("graceful Shutdown endete mit Fehler: {err}"),
        Err(join) => panic!("Server-Task ist abgestürzt: {join}"),
    }
    worker.shutdown().await;
}
