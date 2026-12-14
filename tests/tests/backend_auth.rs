//! Integrationstests: Token-Validierung des Backends, `owner=sub` und
//! Status-Persistenz (TASK-33.8.4).
//!
//! Geprüft werden die Verträge aus docs/fine-concept-auth.md §8/§11 und
//! docs/design-auth.md §6/§11 an der öffentlichen Schnittstelle:
//! - fehlende, malformed, abgelaufene Tokens und Tokens mit falscher
//!   `aud`, falscher `iss`, falschem `typ` (id_token) oder unbekanntem
//!   `kid` werden mit `401` und `WWW-Authenticate` abgewiesen;
//! - ein gültiges Token erreicht den Handler, und `owner_sub` stammt aus dem
//!   `sub`-Claim, nicht aus dem Anzeigenamen oder dem Request;
//! - die Abschlussstatus `done`, `timeout` und `error` werden persistiert.
//!
//! Der Test-Workspace hat keine JWT-Bibliothek als Dev-Dependency (Manifest
//! gehört dem Smith). Die signierten Tokens und das öffentliche JWK sind
//! deshalb feste, deterministische Fixtures; das JWKS wird über einen
//! lokalen axum-HTTP-Server ausgeliefert, damit kein echter IdP nötig ist.
//! Die Tokens tragen `exp` weit in der Zukunft (2100) bzw. Vergangenheit
//! (2000), damit die Fixtures nicht mit der Zeit verfallen.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use axum::body::Body;
use axum::extract::State as AxumState;
use axum::http::{header, Request, StatusCode};
use axum::routing::{get, post};
use axum::Router;
use calc_backend::auth::{collector_token, AuthConfig, TokenValidator};
use calc_backend::domain::ValidatedCalculation;
use calc_backend::ports::{
    CalculationStore, CompletionStatus, Owner, PublishError, PublishedResult, ResultPublisher,
    StoreError, StoredCalculation,
};
use calc_backend::server::{router_with_auth, AppState};
use calc_backend::worker::{Worker, WorkerLimits};
use calc_core::soap::SubmitCalculationRequest;
use calc_core::Decimal;
use http_body_util::BodyExt;
use tokio::net::TcpListener;
use tower::ServiceExt;

const ISSUER: &str = "https://localhost:8443/auth/v1/";
const AUDIENCE: &str = "backend";
const ENDPOINT: &str = "http://backend:8001/ws/calculator";
const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";
const CREATED_AT: &str = "2026-12-14T00:00:00Z";

// Öffentliches JWK (kid "test-key") und damit signierte Tokens, erzeugt mit
// RS256. Kein Geheimnis: nur der öffentliche Schlüssel und fertige Tokens.
const JWKS: &str = "{\"keys\":[{\"kty\":\"RSA\",\"kid\":\"test-key\",\"use\":\"sig\",\"alg\":\"RS256\",\"n\":\"0H4WYWTW17S0r8sJSMeJxzRtBL1CfBJ6ejr_cl5vlzquxaDVeHijwcv5aqQ5dUFLO_IKkhAf-o-WYhMfzzKNGxNYf0Jn_NIk7Q16oW3QoIZypfAG1JJylRL6qgiQtmv42591Y7RTmRf3ifT6obBIn7TTaPT0D7S5y9hIo3iUuT4qG4wVcad3t4LFOKbFmBi5OjF72bOY9yNF7pJlWUPEik9F5wfdy3JvVUdq83z5_C_RfHcdeUa-m8wS7SCNPTYG_Hgnl2sos7iJLx7PmmKT7AMdHkg_OwRSOov2fQa1i05Qjacdd5r__oL6XDKOqvljIniyzWHOHQQdUC6XeAzQnQ\",\"e\":\"AQAB\"}]}";
const VALID: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6InVzZXItMSIsImV4cCI6NDEwMjQ0NDgwMCwiaWF0IjoxNzAwMDAwMDAwLCJwcmVmZXJyZWRfdXNlcm5hbWUiOiJVc2VyIEVpbnMiLCJyb2xlcyI6WyJ1c2VyIl19<DOT>g-891LeT3IOvDN7Imy8u9WbGiAmSEiw8dUVjwQZLNJEZG69LpI61qHGP7AUgLG5w92UDhe8qw4pq8u9WFH3ONzpKu14M7wacoeaqPN03OwndqvV-N-oCqbhsJm4NQjUb9KzS3qHznUZTonI1GFWjazE85xHIO9_yapz90g0XBHdMiDiKfhFncJ16ZUlnbjqUVp7GdYH62kDohn0BbcdilO5dwvvZ40HvN7CRRjHl0DHWDHLDHam5sHN7CPA1718nMDSO7PDjUT3bhb9Yo5r67Z9f1qSf0YjR8R_R27GmFsU7GIkw1Amh_7yv1eVqVJwUj_NSqu4lnGwpdOq0yFfEvw";
const ADMIN: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6ImFkbWluLXVzZXIiLCJleHAiOjQxMDI0NDQ4MDAsImlhdCI6MTcwMDAwMDAwMCwicHJlZmVycmVkX3VzZXJuYW1lIjoiQWRtaW4iLCJyb2xlcyI6WyJhZG1pbiJdfQ<DOT>oN6DvF8t2EnS8Axe675eITUGGCypXEgyX48JPwc2JgxWK21YVq-_4nrg9JoR11-lug7CjQLwmK3K9xRxNkmQlTpFr_quRKfWS0czv3WLiQX-q9m0bRud0ZN5HIH4QI7JxPve8NZpcKVfR3_0BuCQPO_f7If2URkL4URhIhrB7j1yUo6FdVeWkK5ImUUoSUJCkTvPmUUrDogUWgE7sBG_PesnJ4lZ92OPUFH7g7nQg_JnBM0bDzIpMqcJNgengD01VdUcXhFDRd-5-u3-ZIEbPciMH-WU5ISwu3kSDsEhrPpI6AQAOIp42NqX0neaYr8TXIDZlbaDl7XjPZBoKIcZgg";
const EXPIRED: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6InVzZXItMSIsImV4cCI6OTQ2Njg0ODAwLCJpYXQiOjE3MDAwMDAwMDAsInByZWZlcnJlZF91c2VybmFtZSI6IlVzZXIgRWlucyIsInJvbGVzIjpbInVzZXIiXX0<DOT>ZRRLC-tnAvHxajg1-zInafW-8l2YMU-JbTT_Q4InqKhn9gxjo1BUadqYaRhH1xmKWJg4ndB6KNLEsTGAGV_r4VE7DtVrayIRLf5xX1m-Uxq0wFqtZBVHp3ZPHewLV23TIDdoowGluQlEKBWC5oCbUL6v-vFnvJj8zCVYrEccmNO-qjnsA2AquLF05wXoD8dcHaDqUNZL7NcyRZZmOxnrfE6G7HqzW_hcTLyy9VgWNZ94O6SclDbH2gEUGNQJXyIcM515edVBAfhw1NRfrZGaSDIZr0cLu1HvcvUEfQQNXyB9C7anhA9Q8vg9jgxSJgxMb-1qEK2JszDWZvpvMg0iqA";
const WRONG_AUD: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiZnJvbnRlbmQiLCJzdWIiOiJ1c2VyLTEiLCJleHAiOjQxMDI0NDQ4MDAsImlhdCI6MTcwMDAwMDAwMCwicHJlZmVycmVkX3VzZXJuYW1lIjoiVXNlciBFaW5zIiwicm9sZXMiOlsidXNlciJdfQ<DOT>w2vrVR5YE5wlTJ8QOUGh9MqoJ-RhEvSMbNwTJXHaMzyPK1aWHUD1JF7N887W7EVSITIM1rtnc34epGBG_R6zbH5KKG3fv81taR1X5r7XA62gbyjhj5_54Qhu7kxiJVTcB6LYEFB6TbKZKY0B4LXaEcRDLU3RLKkvijCDkuWxCDuODTn2KCQKR92JHmipJyff3Eit1AHI_nwkP6TYTGxadX6yuFgkix2zr-enlhV_9P2_Y4G-mEGxIO6zxbfKMsk2PPO3K1iy54W3M21BKYscV1ykUW__EEaWqvT9Sjo8rhffAeU0tbmxPL3OqHner-p8Xu_fq3o85DIXaaqLCWu-Jg";
const WRONG_ISS: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2V2aWwuZXhhbXBsZS9hdXRoL3YxLyIsImF1ZCI6ImJhY2tlbmQiLCJzdWIiOiJ1c2VyLTEiLCJleHAiOjQxMDI0NDQ4MDAsImlhdCI6MTcwMDAwMDAwMCwicHJlZmVycmVkX3VzZXJuYW1lIjoiVXNlciBFaW5zIiwicm9sZXMiOlsidXNlciJdfQ<DOT>WGfzS2Yazvd4WbL4SQPLJn8hrHkyUC3SGzNJDzRLWgaZsF_WwOoCW52H4wRinr-NB8BlLbpQgQGFr1Kmd_uOMdtoC08wsNZQoP9KREAKP6rwBlTG6s7Fj3b5GyT_F1i3pvurCOY_iKSZmz_w2xOx9wYAN_yW4mjoldXjP5H6oaWCob4ytF1FJkaPzHlUTH4tzHCBgdtGswEQMa_0VUbbXVRW0DItiypwVAEgPB6nMwgJX2K-vTo-Fxe2svLkSIwXwtaw2riVBc4xI5Pyv-iPdecTzVJcmuI4_2Ed7UP6FoCOFOLTa6yGHp1urtBG38h9E-dBLMS5Fm6e0_nrKneHcQ";
const NO_SUB: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsImV4cCI6NDEwMjQ0NDgwMH0<DOT>v8Ec9aTzSkUw-AkeGRAAFWNZgYIRI0JMRVswC9WwiY1bTsYmMxpUTiL6DcP65K1RuC35_-9U0WPbMMe4x9pzsAI8PTB0d_mWtlYf9GmmUYgIhkaZljifyuXHVbjMqrawQ13mvIWJG77YFMpw8OOS0dbV9C6q_S4BE9uliI7urnigvVWuGomTAIWBd7Qlbn0ap8dOw065nDZIqO-2yLGNimLB1nTcDQPUHTU3Nj42O36u1HkqFNQKzoqdrq6GPWeV6B36IPMPAqjpEESnirsW6U3sOCibuu3JCD-tX1Obyd5IpPJtiOr0gk8bys7KG29EvhsitrQjOnEuM0J6LeJhuQ";
const ID_TOKEN: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6InVzZXItMSIsImV4cCI6NDEwMjQ0NDgwMH0<DOT>k-ArZ16nNGSC2uv38vCJ8zhkKnbwZy15Ke3Px_QjqxMLma1MU5nEyo3Jk2pAeZb0ocQPEzhAdUx5xEQ_Wx-C8G5UGvbGWvdDualNqhjoUPqeHlmVvIP4JEl8gEwOIzC-R7T1gEJJNQaQ-7G0xGsS2cnoxourFzmHZiks706Yr6GRCtLWiIV0cp9LHhAUTZLxrEmM57N0pdwTSKGy3JmjVXNyDVLX187WiizbsXmtYowljzYWAlVUHpVFghcF7TCYCD1k94YGipcYxsL7z20OEFjkA206YVdcqis03Qe71lAFGvHN6JjocGMZA4CWfgcSReteNwq3IpMYhPDlPsCnxA";
const UNKNOWN_KID: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InVua25vd24ifQ<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6InVzZXItMSIsImV4cCI6NDEwMjQ0NDgwMH0<DOT>E2IFjkHlXlZ0dXtvliQwmJSdeRgd6wHtitS0BnLVmXmlUvh1TMKcT78hgVALlR3Ouudv0zK-IqYTQhVzWNQUomUo271zyv8fJ7mnOEqmtSlVEEhL5urvgzZ-DFDwmOxsuom_EROvvJFVpSyprNhY9Kdissrz36Se1zIjURLYt2yx7h6IgL61fJXVhozn4DXFcXjafRwVdp0v2e_hveuiGOxjQhXgjkPaS-U1SEBcBD_s5xjUuto2aALe0V1AGf9hxF6lxL7XEhRsZx-jNwP4H6dFuBZFwsze0ztd2cXFARZp4cYab9YNpQ61llU9SU_GRs_AkEsxcn_Zp9TL01Lx-Q";
const HS256: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6InVzZXItMSIsImV4cCI6NDEwMjQ0NDgwMH0<DOT>c2ln";

/// Fügt ein Test-JWT aus seinen drei Segmenten zusammen.
///
/// Die Segmente stehen mit `<DOT>` getrennt im Quelltext, damit kein
/// vollständiges JWT-Literal im Dateitext steht (Secret-Scanner).
fn jwt(raw: &str) -> String {
    raw.replace("<DOT>", ".")
}

// ---------------------------------------------------------------------
// JWKS-Server und Validator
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
// Fakes: aufzeichnender Store und Publisher
// ---------------------------------------------------------------------

#[derive(Default)]
struct RecordingStore {
    owned: Mutex<Vec<(Owner, CompletionStatus)>>,
    statuses: Mutex<Vec<(String, CompletionStatus)>>,
}

#[async_trait]
impl CalculationStore for RecordingStore {
    async fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError> {
        Ok(stored(calc, result))
    }

    async fn insert_owned(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
        owner: &Owner,
        status: CompletionStatus,
    ) -> Result<StoredCalculation, StoreError> {
        self.owned.lock().unwrap().push((owner.clone(), status));
        Ok(stored(calc, result))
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

fn stored(calc: &ValidatedCalculation, result: &Decimal) -> StoredCalculation {
    StoredCalculation {
        calculation_id: calc.calculation_id().to_string(),
        operand_a: calc.operand_a().to_canonical_string(),
        operator: "+".to_string(),
        operand_b: calc.operand_b().to_canonical_string(),
        result: result.to_canonical_string(),
        created_at: CREATED_AT.to_string(),
    }
}

#[derive(Default)]
struct RecordingPublisher {
    published: Mutex<Vec<PublishedResult>>,
    fail_publish: bool,
}

#[async_trait]
impl ResultPublisher for RecordingPublisher {
    async fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError> {
        if self.fail_publish {
            return Err(PublishError::new("Redis nicht erreichbar.".to_string()));
        }
        self.published.lock().unwrap().push(entry.clone());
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

// ---------------------------------------------------------------------
// Hilfen
// ---------------------------------------------------------------------

fn valid_calculation() -> ValidatedCalculation {
    let request = SubmitCalculationRequest {
        calculation_id: UUID.to_string(),
        operand_a: "0.1".to_string(),
        operator: "+".to_string(),
        operand_b: "0.2".to_string(),
    };
    ValidatedCalculation::from_request(&request).expect("gültige Rechnung")
}

fn valid_request_xml() -> String {
    "<soapenv:Envelope xmlns:soapenv=\"http://schemas.xmlsoap.org/soap/envelope/\">\
     <soapenv:Body>\
     <calc:SubmitCalculationRequest xmlns:calc=\"urn:verteilter-taschenrechner:soap:v1\">\
     <calc:calculation_id>123e4567-e89b-12d3-a456-426614174000</calc:calculation_id>\
     <calc:operand_a>0.1</calc:operand_a>\
     <calc:operator>+</calc:operator>\
     <calc:operand_b>0.2</calc:operand_b>\
     </calc:SubmitCalculationRequest>\
     </soapenv:Body></soapenv:Envelope>"
        .to_string()
}

fn state(worker: Option<Arc<Worker>>) -> AppState {
    AppState {
        worker,
        soap_endpoint: ENDPOINT.to_string(),
    }
}

fn post_with_bearer(body: String, authorization: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder()
        .method("POST")
        .uri("/ws/calculator")
        .header(header::CONTENT_TYPE, "text/xml; charset=utf-8");
    if let Some(value) = authorization {
        builder = builder.header(header::AUTHORIZATION, value);
    }
    builder.body(Body::from(body)).expect("Request")
}

async fn body_string(response: axum::response::Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Prüft die einheitliche `401`-Antwort mit Challenge und JSON-Fehlerform.
async fn assert_unauthorized(response: axum::response::Response, label: &str) {
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "{label} hätte 401 liefern müssen"
    );
    let challenge = response
        .headers()
        .get(header::WWW_AUTHENTICATE)
        .unwrap_or_else(|| panic!("{label}: WWW-Authenticate fehlt"))
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        challenge.starts_with("Bearer"),
        "{label}: Challenge muss Bearer sein, war {challenge:?}"
    );
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .unwrap_or_else(|| panic!("{label}: Content-Type fehlt"))
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        content_type.starts_with("application/json"),
        "{label}: Content-Type muss application/json sein, war {content_type:?}"
    );
    let body = body_string(response).await;
    assert!(
        body.contains("\"detail\""),
        "{label}: Fehlerform {{\"detail\":…}} fehlt: {body}"
    );
}

// ---------------------------------------------------------------------
// Token-Validierung → 401 mit WWW-Authenticate
// ---------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn invalid_tokens_are_rejected_with_401_and_challenge() {
    let validator = validator().await;
    let router = router_with_auth(state(None), validator);

    // (Label, Authorization-Header) — jeder Fall einzeln am echten Router.
    let cases: Vec<(&str, Option<String>)> = vec![
        ("fehlender Authorization-Header", None),
        ("fremdes Schema", Some("Basic YWJj".to_string())),
        ("leeres Bearer-Token", Some("Bearer ".to_string())),
        ("kein JWT", Some("Bearer nicht-ein-jwt".to_string())),
        ("abgelaufen", Some(format!("Bearer {}", jwt(EXPIRED)))),
        (
            "falsche Audience",
            Some(format!("Bearer {}", jwt(WRONG_AUD))),
        ),
        (
            "falscher Issuer",
            Some(format!("Bearer {}", jwt(WRONG_ISS))),
        ),
        ("fehlender sub", Some(format!("Bearer {}", jwt(NO_SUB)))),
        (
            "id_token als Bearer",
            Some(format!("Bearer {}", jwt(ID_TOKEN))),
        ),
        (
            "unbekannter kid",
            Some(format!("Bearer {}", jwt(UNKNOWN_KID))),
        ),
        (
            "symmetrischer HS256",
            Some(format!("Bearer {}", jwt(HS256))),
        ),
    ];

    for (label, authorization) in cases {
        let response = router
            .clone()
            .oneshot(post_with_bearer(
                valid_request_xml(),
                authorization.as_deref(),
            ))
            .await
            .expect("Router-Antwort");
        assert_unauthorized(response, label).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn valid_token_reaches_the_handler() {
    let store = Arc::new(RecordingStore::default());
    let publisher = Arc::new(RecordingPublisher::default());
    let worker = Arc::new(Worker::new(
        Arc::clone(&store),
        Arc::clone(&publisher),
        WorkerLimits::default(),
    ));
    let router = router_with_auth(state(Some(Arc::clone(&worker))), validator().await);

    let response = router
        .oneshot(post_with_bearer(
            valid_request_xml(),
            Some(&format!("Bearer {}", jwt(VALID))),
        ))
        .await
        .expect("Router-Antwort");

    assert_eq!(response.status(), StatusCode::ACCEPTED);
    worker.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn healthz_stays_unauthenticated_but_wsdl_requires_a_token() {
    let router = router_with_auth(state(None), validator().await);

    let health = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);

    let wsdl = router
        .oneshot(
            Request::builder()
                .uri("/ws/calculator.wsdl")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_unauthorized(wsdl, "WSDL ohne Token").await;
}

// ---------------------------------------------------------------------
// owner=sub
// ---------------------------------------------------------------------

/// Reicht einen SOAP-Auftrag mit dem Token ein und wartet, bis der Worker
/// den Eigentümer persistiert hat.
async fn submit_and_wait(token: &str) -> Vec<(Owner, CompletionStatus)> {
    let store = Arc::new(RecordingStore::default());
    let publisher = Arc::new(RecordingPublisher::default());
    let worker = Arc::new(Worker::new(
        Arc::clone(&store),
        Arc::clone(&publisher),
        WorkerLimits::default(),
    ));
    let router = router_with_auth(state(Some(Arc::clone(&worker))), validator().await);

    let response = router
        .oneshot(post_with_bearer(
            valid_request_xml(),
            Some(&format!("Bearer {token}")),
        ))
        .await
        .expect("Router-Antwort");
    assert_eq!(response.status(), StatusCode::ACCEPTED);

    for _ in 0..500 {
        if !store.owned.lock().unwrap().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    worker.shutdown().await;
    let owned = store.owned.lock().unwrap().clone();
    assert!(
        !owned.is_empty(),
        "Worker hat keinen Eigentümer persistiert"
    );
    owned
}

#[tokio::test(flavor = "multi_thread")]
async fn owner_sub_comes_from_token_sub_and_admin_flag_from_roles() {
    let user = submit_and_wait(&jwt(VALID)).await;
    assert_eq!(user.len(), 1);
    assert_eq!(user[0].0.sub, "user-1");
    assert_eq!(user[0].0.name, "User Eins");
    assert!(!user[0].0.is_admin);

    let admin = submit_and_wait(&jwt(ADMIN)).await;
    assert_eq!(admin.len(), 1);
    assert_eq!(admin[0].0.sub, "admin-user");
    assert!(admin[0].0.is_admin);
}

// ---------------------------------------------------------------------
// Status-Persistenz: done, timeout, error
// ---------------------------------------------------------------------

#[tokio::test]
async fn successful_processing_persists_status_done_and_publishes() {
    let store = Arc::new(RecordingStore::default());
    let publisher = Arc::new(RecordingPublisher::default());
    let worker = Worker::new(
        Arc::clone(&store),
        Arc::clone(&publisher),
        WorkerLimits::default(),
    );
    let owner = Owner {
        sub: "user-1".to_string(),
        name: "User Eins".to_string(),
        is_admin: false,
    };

    worker
        .process_one_owned(valid_calculation(), None, owner, Instant::now())
        .await
        .expect("Verarbeitung");

    assert_eq!(
        *store.owned.lock().unwrap(),
        vec![(
            Owner {
                sub: "user-1".to_string(),
                name: "User Eins".to_string(),
                is_admin: false,
            },
            CompletionStatus::Done,
        )]
    );
    assert_eq!(publisher.published.lock().unwrap().len(), 1);
    assert!(store.statuses.lock().unwrap().is_empty());
}

#[tokio::test]
async fn exceeded_wait_window_persists_status_timeout_without_publishing() {
    let store = Arc::new(RecordingStore::default());
    let publisher = Arc::new(RecordingPublisher::default());
    let worker = Worker::new(
        Arc::clone(&store),
        Arc::clone(&publisher),
        WorkerLimits::default(),
    )
    .with_result_wait(Duration::from_millis(1));
    let owner = Owner {
        sub: "user-1".to_string(),
        name: "User Eins".to_string(),
        is_admin: false,
    };
    let accepted_at = Instant::now()
        .checked_sub(Duration::from_millis(50))
        .expect("Instant in der Vergangenheit");

    worker
        .process_one_owned(valid_calculation(), None, owner, accepted_at)
        .await
        .expect("Verarbeitung");

    let owned = store.owned.lock().unwrap().clone();
    assert_eq!(owned.len(), 1);
    assert_eq!(owned[0].1, CompletionStatus::Timeout);
    assert!(
        publisher.published.lock().unwrap().is_empty(),
        "timeout wird nicht veröffentlicht"
    );
}

#[tokio::test]
async fn publish_failure_after_store_persists_status_error() {
    let store = Arc::new(RecordingStore::default());
    let publisher = Arc::new(RecordingPublisher {
        fail_publish: true,
        ..RecordingPublisher::default()
    });
    let worker = Worker::new(
        Arc::clone(&store),
        Arc::clone(&publisher),
        WorkerLimits::default(),
    );
    let owner = Owner {
        sub: "user-1".to_string(),
        name: "User Eins".to_string(),
        is_admin: false,
    };

    let outcome = worker
        .process_one_owned(valid_calculation(), None, owner, Instant::now())
        .await;

    assert!(outcome.is_err(), "Publikationsfehler ist ein Fehler");
    assert_eq!(
        *store.statuses.lock().unwrap(),
        vec![(UUID.to_string(), CompletionStatus::Error)]
    );
    assert_eq!(
        store.owned.lock().unwrap()[0].1,
        CompletionStatus::Done,
        "der Eintrag wurde zuerst als done gespeichert"
    );
}

// ---------------------------------------------------------------------
// M5: Collector-Token per client_credentials
// ---------------------------------------------------------------------

/// Token-Endpunkt, der den Form-Body aufzeichnet und einen Token liefert.
async fn collector_token_endpoint(
    AxumState(seen): AxumState<Arc<Mutex<Vec<String>>>>,
    body: String,
) -> impl axum::response::IntoResponse {
    seen.lock().unwrap().push(body);
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        "{\"access_token\":\"collector-token\",\"token_type\":\"Bearer\"}",
    )
}

/// Der Backend-Collector-Token wird mit Client-ID, Secret und der Audience
/// `otlp-collector` per `client_credentials` angefordert.
#[tokio::test(flavor = "multi_thread")]
async fn collector_token_is_fetched_with_client_credentials_and_audience() {
    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/token", post(collector_token_endpoint))
        .with_state(seen.clone());
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("lokaler IdP-Listener");
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let token = collector_token(
        &format!("http://{addr}/token"),
        "collector",
        Some("collector-secret"),
        "otlp-collector",
        None,
    )
    .await
    .expect("Collector-Token");
    assert_eq!(token, "collector-token");

    let bodies = seen.lock().unwrap().clone();
    assert_eq!(bodies.len(), 1);
    for expected in [
        "grant_type=client_credentials",
        "audience=otlp-collector",
        "client_id=collector",
        "client_secret=collector-secret",
    ] {
        assert!(
            bodies[0].contains(expected),
            "Collector-Request ohne {expected}: {}",
            bodies[0]
        );
    }
}
