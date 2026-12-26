//! Integrationstests: BFF-Authentifizierung des Frontends (M11, TASK-33.8.5).
//!
//! Vertrag aus docs/fine-concept-auth.md §7/§8/§9 und docs/design-auth.md
//! §4/§5/§6/§11, geprüft an der öffentlichen Schnittstelle
//! `router_with_auth` (tower-oneshot, kein Netzwerk) und `HttpOidcClient`
//! gegen einen lokalen Fake-IdP:
//! - `/auth/login` legt state/nonce an, leitet zum IdP und nutzt PKCE S256;
//! - der Callback lehnt ungültigen state, fehlenden Code, falsche Nonce und
//!   inaktive Introspektion ab, ohne ein Session-Cookie zu setzen;
//! - das Session-Cookie ist HttpOnly/Secure/SameSite; manipulierte Signatur
//!   und unbekannte Session ergeben `401`;
//! - geschützte Routen ohne Session sind `401`, `/healthz` und `/api/health`
//!   bleiben offen;
//! - `/api/results/{id}` folgt der Rechte-Matrix mit einheitlicher `404`;
//! - Historie: `user` max. 10, `admin` Union max. 30;
//! - der Rechenpfad tauscht den User-Token (der IdP erhält ihn unverändert,
//!   damit `sub` erhalten bleibt) gegen einen Backend-Token; der
//!   Backend-Client nutzt `client_credentials`.
//!
//! Tokens werden programmatisch aus JSON-Segmenten zusammengesetzt (kein
//! JWT-Literal im Dateitext); das Test-Workspace hat kein serde_json.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::{Body, Bytes};
use axum::extract::State as AxumState;
use axum::http::{header, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::Router;
use calc_core::otel::TraceParent;
use calc_core::soap::SubmitCalculationRequest;
use calc_frontend::api::{router_with_auth, AppState};
use calc_frontend::auth::{
    authorization_url, form_encode, AuthConfig, AuthError, AuthState, Authenticated,
    HttpOidcClient, Identity, Introspection, OidcClient, TokenSet,
};
use calc_frontend::db_reader::{HISTORY_ADMIN_QUERY, HISTORY_USER_QUERY, RESULT_QUERY};
use calc_frontend::ports::{
    BackendClient, BackendError, HealthChecker, HistoryEntry, HistoryError, HistoryOwner,
    HistoryReader, RedisError, ResultReader, StreamOutcome, StreamResult,
};
use calc_frontend::session::{base64url_encode, code_challenge, sign_session, unix_now, Session};
use http_body_util::BodyExt;
use tower::ServiceExt;

const ISSUER: &str = "https://idp.example/auth/v1/";
const CLIENT_ID: &str = "bff";
/// Mindestens 32 Zeichen (AuthConfig verlangt das).
/// Testdummy, kein Geheimnis: DevSkim meldet das Literal als Token (DS173237).
const SESSION_SECRET: &str = "0123456789abcdef0123456789abcdef"; // devskim: ignore DS173237
const USER_SUB: &str = "user-1";
const ADMIN_SUB: &str = "admin-user";
const CREATED_AT: &str = "2026-12-14T00:00:00Z";

const OWN_DONE: &str = "11111111-1111-4111-8111-111111111111";
const OWN_TIMEOUT: &str = "55555555-5555-4555-8555-555555555555";
const FOREIGN_DONE: &str = "22222222-2222-4222-8222-222222222222";
const FOREIGN_TIMEOUT: &str = "33333333-3333-4333-8333-333333333333";
const MISSING: &str = "44444444-4444-4444-8444-444444444444";

// ---------------------------------------------------------------------
// Hilfen
// ---------------------------------------------------------------------

async fn body_string(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn location(response: &Response) -> String {
    response
        .headers()
        .get(header::LOCATION)
        .expect("Location-Header fehlt")
        .to_str()
        .unwrap()
        .to_string()
}

fn set_cookie(response: &Response) -> Option<String> {
    response
        .headers()
        .get(header::SET_COOKIE)
        .map(|value| value.to_str().unwrap().to_string())
}

/// Erster Teil des `Set-Cookie`-Headers als Request-Cookie-Paar.
fn cookie_pair(set_cookie: &str) -> String {
    set_cookie.split(';').next().unwrap().trim().to_string()
}

/// Alle `Set-Cookie`-Header einer Antwort (Login-Callback setzt mehrere).
fn set_cookies(response: &Response) -> Vec<String> {
    response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|value| value.to_str().unwrap().to_string())
        .collect()
}

/// Das `Set-Cookie` mit genau diesem Cookie-Namen, falls vorhanden.
fn find_cookie<'a>(cookies: &'a [String], name: &str) -> Option<&'a String> {
    let prefix = format!("{name}=");
    cookies.iter().find(|cookie| cookie.starts_with(&prefix))
}

/// Das kurzlebige Login-state-Cookie muss gelöscht worden sein.
fn assert_login_state_cleared(response: &Response, context: &str) {
    let cookies = set_cookies(response);
    let cleared = find_cookie(&cookies, "calc_login_state")
        .unwrap_or_else(|| panic!("{context}: calc_login_state muss gelöscht werden: {cookies:?}"));
    assert!(
        cleared.contains("Max-Age=0"),
        "{context}: calc_login_state muss mit Max-Age=0 gelöscht werden: {cleared}"
    );
}

/// Die Antwort darf kein Session-Cookie setzen.
fn assert_no_session_cookie(response: &Response, context: &str) {
    let cookies = set_cookies(response);
    assert!(
        find_cookie(&cookies, "calc_session").is_none(),
        "{context}: es darf kein Session-Cookie gesetzt werden: {cookies:?}"
    );
}

/// Wert eines Query-Parameters (die Testwerte sind unreserved, kein Decoding).
fn query_param(url: &str, name: &str) -> Option<String> {
    let query = url.split_once('?')?.1;
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name).then(|| value.to_string())
    })
}

/// Prüft die Fehlerform `{"detail":"…"}` und liefert den detail-Wert.
fn detail_of(body: &str) -> String {
    let rest = body
        .strip_prefix("{\"detail\":\"")
        .unwrap_or_else(|| panic!("Fehlerform {{\"detail\":…}} erwartet: {body}"));
    let value = rest
        .strip_suffix("\"}")
        .unwrap_or_else(|| panic!("Fehlerform muss nach detail enden: {body}"));
    assert!(!value.is_empty(), "detail darf nicht leer sein: {body}");
    value.to_string()
}

fn get_request(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

fn post_request(uri: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{}"))
        .unwrap()
}

fn get_cookie(uri: &str, cookie: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap()
}

fn post_cookie(uri: &str, cookie: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie)
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn empty_state() -> AppState {
    AppState {
        backend_client: None,
        result_reader: None,
        history_reader: None,
        health: None,
        otel: None,
    }
}

fn history_state(reader: Arc<dyn HistoryReader>) -> AppState {
    AppState {
        history_reader: Some(reader),
        ..empty_state()
    }
}

// ---------------------------------------------------------------------
// Token-Fixtures: programmatisch zusammengesetzt, kein JWT-Literal
// ---------------------------------------------------------------------

fn b64(text: &str) -> String {
    base64url_encode(text.as_bytes())
}

fn token(header_json: &str, payload_json: &str) -> String {
    format!(
        "{}.{}.{}",
        b64(header_json),
        b64(payload_json),
        b64("test-signatur")
    )
}

fn roles_json(roles: &[&str]) -> String {
    roles
        .iter()
        .map(|role| format!("\"{role}\""))
        .collect::<Vec<_>>()
        .join(",")
}

/// Access-Token mit `typ` `at+jwt`, gültigem Issuer, eigener Audience und
/// nicht abgelaufenem `exp`.
fn access_token(sub: &str, roles: &[&str]) -> String {
    let exp = unix_now() + 3600;
    token(
        "{\"alg\":\"RS256\",\"typ\":\"at+jwt\"}",
        &format!(
            "{{\"sub\":\"{sub}\",\"iss\":\"{ISSUER}\",\"aud\":\"frontend\",\"exp\":{exp},\"roles\":[{}],\"preferred_username\":\"{sub}\"}}",
            roles_json(roles)
        ),
    )
}

fn id_token(nonce: &str) -> String {
    token(
        "{\"alg\":\"RS256\",\"typ\":\"JWT\"}",
        &format!("{{\"sub\":\"{USER_SUB}\",\"nonce\":\"{nonce}\"}}"),
    )
}

/// Laufzeit-Zufallswert als Hex-String aus der Entropiequelle des Systems.
/// So steht kein konstanter Fixture-Wert als kryptografisches Geheimnis im
/// Dateitext (CodeQL `rust/hard-coded-cryptographic-value`).
fn random_hex(len: usize) -> String {
    use std::fmt::Write as _;
    use std::io::Read;

    let mut bytes = Vec::with_capacity(len);
    std::fs::File::open("/dev/urandom")
        .expect("/dev/urandom muss lesbar sein")
        .take(len as u64)
        .read_to_end(&mut bytes)
        .expect("/dev/urandom muss Zufall liefern");
    assert_eq!(bytes.len(), len, "/dev/urandom muss {len} Bytes liefern");

    let mut hex = String::with_capacity(len * 2);
    for byte in bytes {
        write!(hex, "{byte:02x}").expect("Schreiben in String kann nicht fehlschlagen");
    }
    hex
}

/// Backend-Access-Token (JWT) mit frei waehlbarem Subjekt und Audience.
fn backend_token(sub: &str, aud: &str) -> String {
    let exp = unix_now() + 3600;
    token(
        "{\"alg\":\"RS256\",\"typ\":\"at+jwt\"}",
        &format!(
            "{{\"sub\":\"{sub}\",\"iss\":\"{ISSUER}\",\"aud\":\"{aud}\",\"exp\":{exp}}}"
        ),
    )
}

// ---------------------------------------------------------------------
// Fakes
// ---------------------------------------------------------------------

/// IdP-Fake: liefert vorgegebene Tokens und zeichnet auf, was das BFF sendet.
struct FakeOidc {
    access_token: Mutex<String>,
    id_token: Mutex<Option<String>>,
    introspection: Mutex<Introspection>,
    exchanged_codes: Mutex<Vec<(String, String)>>,
    backend_subjects: Mutex<Vec<String>>,
    client_credential_calls: Mutex<usize>,
    backend_token: Mutex<String>,
    service_token: String,
    /// Antwort des naechsten Refresh; `None` meldet einen Fehler.
    refresh_result: Mutex<Option<TokenSet>>,
}

impl FakeOidc {
    fn new() -> Self {
        Self {
            access_token: Mutex::new(String::new()),
            id_token: Mutex::new(None),
            introspection: Mutex::new(Introspection {
                active: true,
                sub: None,
            }),
            exchanged_codes: Mutex::new(Vec::new()),
            backend_subjects: Mutex::new(Vec::new()),
            client_credential_calls: Mutex::new(0),
            backend_token: Mutex::new("backend-token".to_string()),
            service_token: "service-token".to_string(),
            refresh_result: Mutex::new(None),
        }
    }
}

#[async_trait]
impl OidcClient for FakeOidc {
    async fn exchange_code(&self, code: &str, verifier: &str) -> Result<TokenSet, AuthError> {
        self.exchanged_codes
            .lock()
            .unwrap()
            .push((code.to_string(), verifier.to_string()));
        Ok(TokenSet {
            access_token: self.access_token.lock().unwrap().clone(),
            refresh_token: None,
            id_token: self.id_token.lock().unwrap().clone(),
            expires_in: 300,
        })
    }

    async fn refresh(&self, _refresh_token: &str) -> Result<TokenSet, AuthError> {
        self.refresh_result
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| AuthError::new("Refresh wird in diesem Test nicht verwendet."))
    }

    async fn introspect(&self, _token: &str) -> Result<Introspection, AuthError> {
        Ok(self.introspection.lock().unwrap().clone())
    }

    async fn exchange_for_backend(&self, subject_token: &str) -> Result<String, AuthError> {
        self.backend_subjects
            .lock()
            .unwrap()
            .push(subject_token.to_string());
        Ok(self.backend_token.lock().unwrap().clone())
    }

    async fn client_credentials(&self) -> Result<String, AuthError> {
        *self.client_credential_calls.lock().unwrap() += 1;
        Ok(self.service_token.clone())
    }
}

/// Setzt die beiden Pflicht-Redirect-URIs jeder Testkonfiguration; die
/// Konfiguration hat keine stillen Defaults mehr (TASK-91: WebUI-Port 8140).
fn insert_required_uris(map: &mut HashMap<String, String>) {
    map.insert(
        "OIDC_REDIRECT_URI".to_string(),
        "https://localhost:8140/login/oauth2/code/rauthy".to_string(),
    );
    map.insert(
        "OIDC_POST_LOGOUT_REDIRECT_URI".to_string(),
        "https://localhost:8140/".to_string(),
    );
}

fn auth_config() -> AuthConfig {
    let mut map = HashMap::new();
    map.insert("OIDC_ISSUER".to_string(), ISSUER.to_string());
    map.insert("OIDC_CLIENT_ID_BFF".to_string(), CLIENT_ID.to_string());
    map.insert("SESSION_SECRET".to_string(), SESSION_SECRET.to_string());
    map.insert("OIDC_AUDIENCE_FRONTEND".to_string(), "frontend".to_string());
    map.insert("OIDC_AUDIENCE_BACKEND".to_string(), "backend".to_string());
    insert_required_uris(&mut map);
    AuthConfig::from_map(&map).expect("Testkonfiguration ist vollständig")
}

fn auth_state(oidc: Arc<FakeOidc>) -> AuthState {
    AuthState::new(auth_config(), oidc)
}

fn session(sub: &str, roles: &[&str]) -> Session {
    Session {
        sub: sub.to_string(),
        name: sub.to_string(),
        roles: roles.iter().map(|role| role.to_string()).collect(),
        access_token: format!("access-{sub}"),
        refresh_token: None,
        id_token: None,
        expires_at: unix_now() + 3600,
    }
}

/// Legt die Session an und liefert das signierte `calc_session`-Cookie-Paar.
fn cookie_for(auth: &AuthState, session: Session) -> String {
    cookie_and_id_for(auth, session).0
}

/// Wie [`cookie_for`], gibt aber zusaetzlich die Session-ID zurueck, damit
/// der Test den gespeicherten Zustand nach dem Request pruefen kann.
fn cookie_and_id_for(auth: &AuthState, session: Session) -> (String, String) {
    let id = auth.sessions.insert(session);
    (
        format!(
            "calc_session={}",
            sign_session(&auth.config.session_secret, &id)
        ),
        id,
    )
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

/// Ergebnis-Reader für den authentifizierten Rechenpfad.
struct FakeStreamReader;

#[async_trait]
impl ResultReader for FakeStreamReader {
    async fn read_result(&self, calculation_id: &str) -> Result<StreamOutcome, RedisError> {
        Ok(StreamOutcome::Result(StreamResult {
            calculation_id: calculation_id.to_string(),
            operand_a: "1".to_string(),
            operator: "+".to_string(),
            operand_b: "2".to_string(),
            result: "3".to_string(),
            created_at: CREATED_AT.to_string(),
            traceparent: "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01".to_string(),
        }))
    }
}

/// Backend-Fake: trennt anonyme und authentifizierte Aufrufe.
#[derive(Default)]
struct FakeBackend {
    authenticated_tokens: Mutex<Vec<String>>,
    plain_calls: Mutex<usize>,
}

#[async_trait]
impl BackendClient for FakeBackend {
    async fn submit(
        &self,
        _request: &SubmitCalculationRequest,
        _traceparent: Option<&str>,
    ) -> Result<(), BackendError> {
        *self.plain_calls.lock().unwrap() += 1;
        Ok(())
    }

    async fn submit_authenticated(
        &self,
        _request: &SubmitCalculationRequest,
        _traceparent: Option<&str>,
        bearer_token: &str,
    ) -> Result<(), BackendError> {
        self.authenticated_tokens
            .lock()
            .unwrap()
            .push(bearer_token.to_string());
        Ok(())
    }
}

/// Ein gespeicherter Eintrag mit Eigentümer und Abschlussstatus.
struct StoredResult {
    entry: HistoryEntry,
    owner: String,
    status: &'static str,
}

/// DB-Fake für den Einzelabruf. Er bildet die dokumentierte Rechte-Matrix ab
/// (eigene Einträge jeder Art, fremde nur `admin` und nur `done`/`error`);
/// die SQL-Regel selbst wird zusätzlich über `RESULT_QUERY` geprüft, weil
/// ohne PostgreSQL nur die Konstante beobachtbar ist.
struct FakeResults {
    entries: HashMap<String, StoredResult>,
    seen_owners: Mutex<Vec<HistoryOwner>>,
}

#[async_trait]
impl HistoryReader for FakeResults {
    async fn latest(&self) -> Result<Vec<HistoryEntry>, HistoryError> {
        Ok(Vec::new())
    }

    async fn find_result(
        &self,
        calculation_id: &str,
        owner: &HistoryOwner,
    ) -> Result<Option<HistoryEntry>, HistoryError> {
        self.seen_owners.lock().unwrap().push(owner.clone());
        Ok(match self.entries.get(calculation_id) {
            Some(stored) if stored.owner == owner.sub => Some(stored.entry.clone()),
            Some(stored) if owner.is_admin && stored.status != "timeout" => {
                Some(stored.entry.clone())
            }
            _ => None,
        })
    }
}

/// Historien-Fake: liefert je nach Rolle die vorbereiteten Zeilen.
struct FakeHistory {
    user_entries: Vec<HistoryEntry>,
    admin_entries: Vec<HistoryEntry>,
    seen: Mutex<Vec<HistoryOwner>>,
}

#[async_trait]
impl HistoryReader for FakeHistory {
    async fn latest(&self) -> Result<Vec<HistoryEntry>, HistoryError> {
        Ok(Vec::new())
    }

    async fn latest_for(
        &self,
        owner: &HistoryOwner,
        _traceparent: Option<&TraceParent>,
    ) -> Result<Vec<HistoryEntry>, HistoryError> {
        self.seen.lock().unwrap().push(owner.clone());
        Ok(if owner.is_admin {
            self.admin_entries.clone()
        } else {
            self.user_entries.clone()
        })
    }
}

fn entry(id: &str, result: &str) -> HistoryEntry {
    HistoryEntry {
        calculation_id: id.to_string(),
        operand_a: "0.1".to_string(),
        operator: "+".to_string(),
        operand_b: "0.2".to_string(),
        result: result.to_string(),
        created_at: CREATED_AT.to_string(),
    }
}

fn entries(count: usize, prefix: &str) -> Vec<HistoryEntry> {
    (0..count)
        .map(|i| {
            entry(
                &format!("00000000-0000-4000-8000-{i:012}"),
                &format!("{prefix}{i}"),
            )
        })
        .collect()
}

fn entry_json(entry: &HistoryEntry) -> String {
    format!(
        "{{\"calculation_id\":\"{}\",\"operand_a\":\"{}\",\"operator\":\"{}\",\"operand_b\":\"{}\",\"result\":\"{}\",\"created_at\":\"{}\"}}",
        entry.calculation_id,
        entry.operand_a,
        entry.operator,
        entry.operand_b,
        entry.result,
        entry.created_at,
    )
}

// ---------------------------------------------------------------------
// Login, Callback und Session-Cookie
// ---------------------------------------------------------------------

#[tokio::test]
async fn login_redirects_to_idp_with_state_nonce_and_pkce_challenge() {
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let app = router_with_auth(empty_state(), auth.clone());

    let response = app.oneshot(get_request("/auth/login")).await.unwrap();

    assert!(
        response.status().is_redirection(),
        "/auth/login muss zum IdP weiterleiten, war {}",
        response.status()
    );
    let url = location(&response);
    assert!(
        url.starts_with(&auth.config.authorization_endpoint),
        "Weiterleitung muss zum Authorization-Endpunkt gehen: {url}"
    );
    for expected in [
        "response_type=code",
        "client_id=bff",
        "code_challenge_method=S256",
        "state=",
        "nonce=",
        "code_challenge=",
    ] {
        assert!(url.contains(expected), "Autorisations-URL ohne {expected}: {url}");
    }

    let state = query_param(&url, "state").expect("state in der URL");
    let nonce = query_param(&url, "nonce").expect("nonce in der URL");
    assert_eq!(auth.pending.len(), 1, "genau ein offener Login-Vorgang");
    let pending = auth.pending.take(&state).expect("state muss gespeichert sein");
    assert_eq!(pending.nonce, nonce, "gespeicherte Nonce muss die der URL sein");
    assert_eq!(
        code_challenge(&pending.code_verifier),
        query_param(&url, "code_challenge").unwrap(),
        "PKCE-Challenge muss S256 über den Verifier sein"
    );
}

#[tokio::test]
async fn callback_rejects_invalid_state_and_missing_code_without_session_cookie() {
    let app = router_with_auth(empty_state(), auth_state(Arc::new(FakeOidc::new())));

    for (label, uri) in [
        ("unbekannter state", "/auth/callback?code=code-1&state=unbekannt"),
        ("fehlender code", "/auth/callback?state=irgendwas"),
        ("fehlender state", "/auth/callback?code=code-1"),
        ("IdP-Fehler", "/auth/callback?error=access_denied"),
    ] {
        let response = app.clone().oneshot(get_request(uri)).await.unwrap();
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{label} hätte 400 liefern müssen"
        );
        assert_no_session_cookie(&response, label);
        assert_login_state_cleared(&response, label);
        detail_of(&body_string(response).await);
    }
}

#[tokio::test]
async fn callback_sets_hardened_session_cookie_that_unlocks_protected_routes() {
    let oidc = Arc::new(FakeOidc::new());
    let auth = auth_state(oidc.clone());
    let app = router_with_auth(empty_state(), auth.clone());

    let login = app.clone().oneshot(get_request("/auth/login")).await.unwrap();
    let login_cookie = set_cookie(&login).expect("/auth/login muss das state-Cookie setzen");
    let url = location(&login);
    let state = query_param(&url, "state").unwrap();
    let nonce = query_param(&url, "nonce").unwrap();
    *oidc.access_token.lock().unwrap() = access_token(USER_SUB, &["user"]);
    *oidc.id_token.lock().unwrap() = Some(id_token(&nonce));

    let response = app
        .oneshot(get_cookie(
            &format!("/auth/callback?code=code-1&state={state}"),
            &cookie_pair(&login_cookie),
        ))
        .await
        .unwrap();

    assert!(
        response.status().is_redirection(),
        "erfolgreicher Callback muss weiterleiten, war {}",
        response.status()
    );
    let cookies = set_cookies(&response);
    let cookie_header = find_cookie(&cookies, "calc_session")
        .expect("erfolgreicher Callback muss das Session-Cookie setzen")
        .clone();
    for attribute in ["calc_session=", "Path=/", "HttpOnly", "Secure", "SameSite=Lax", "Max-Age="] {
        assert!(
            cookie_header.contains(attribute),
            "Session-Cookie ohne {attribute}: {cookie_header}"
        );
    }
    assert!(auth.pending.is_empty(), "state muss einmalig verbraucht sein");
    assert_eq!(auth.sessions.len(), 1);
    assert_login_state_cleared(&response, "erfolgreicher Callback");

    let exchanged = oidc.exchanged_codes.lock().unwrap().clone();
    assert_eq!(exchanged.len(), 1);
    assert_eq!(exchanged[0].0, "code-1");
    assert_eq!(
        code_challenge(&exchanged[0].1),
        query_param(&url, "code_challenge").unwrap(),
        "der ausgetauschte Verifier muss zur Challenge passen"
    );

    // Das Cookie entsperrt eine geschützte Route (gleicher Auth-Zustand).
    let reader = Arc::new(FakeHistory {
        user_entries: entries(1, "eigen-"),
        admin_entries: Vec::new(),
        seen: Mutex::new(Vec::new()),
    });
    let protected = router_with_auth(history_state(reader), auth);
    let response = protected
        .oneshot(get_cookie("/api/history", &cookie_pair(&cookie_header)))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn callback_rejects_nonce_mismatch_and_inactive_introspection() {
    let oidc = Arc::new(FakeOidc::new());
    let auth = auth_state(oidc.clone());
    let app = router_with_auth(empty_state(), auth.clone());

    let login = app.clone().oneshot(get_request("/auth/login")).await.unwrap();
    let login_cookie = set_cookie(&login).expect("/auth/login muss das state-Cookie setzen");
    let state = query_param(&location(&login), "state").unwrap();
    *oidc.access_token.lock().unwrap() = access_token(USER_SUB, &["user"]);
    let real_nonce = query_param(&location(&login), "nonce").unwrap();
    let mut wrong_nonce = random_hex(16);
    while wrong_nonce == real_nonce {
        wrong_nonce = random_hex(16);
    }
    *oidc.id_token.lock().unwrap() = Some(id_token(&wrong_nonce));

    let response = app
        .clone()
        .oneshot(get_cookie(
            &format!("/auth/callback?code=code-1&state={state}"),
            &cookie_pair(&login_cookie),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "falsche Nonce");
    assert_no_session_cookie(&response, "falsche Nonce");
    assert_login_state_cleared(&response, "falsche Nonce");

    let login = app.clone().oneshot(get_request("/auth/login")).await.unwrap();
    let login_cookie = set_cookie(&login).expect("/auth/login muss das state-Cookie setzen");
    let url = location(&login);
    let state = query_param(&url, "state").unwrap();
    let nonce = query_param(&url, "nonce").unwrap();
    *oidc.id_token.lock().unwrap() = Some(id_token(&nonce));
    *oidc.introspection.lock().unwrap() = Introspection {
        active: false,
        sub: None,
    };

    let response = app
        .oneshot(get_cookie(
            &format!("/auth/callback?code=code-1&state={state}"),
            &cookie_pair(&login_cookie),
        ))
        .await
        .unwrap();
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "inaktiver Token muss abgelehnt werden"
    );
    assert_no_session_cookie(&response, "inaktiver Token");
    assert_login_state_cleared(&response, "inaktiver Token");
}

#[tokio::test]
async fn callback_without_state_cookie_is_rejected_without_consuming_pending_login() {
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let app = router_with_auth(empty_state(), auth.clone());

    let login = app.clone().oneshot(get_request("/auth/login")).await.unwrap();
    let state = query_param(&location(&login), "state").unwrap();
    assert_eq!(auth.pending.len(), 1, "Login muss einen offenen Vorgang anlegen");

    let response = app
        .oneshot(get_request(&format!("/auth/callback?code=code-1&state={state}")))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        auth.pending.len(),
        1,
        "ohne state-Cookie darf der PendingLogin nicht verbraucht werden"
    );
    assert_no_session_cookie(&response, "fehlendes state-Cookie");
    assert_login_state_cleared(&response, "fehlendes state-Cookie");
    detail_of(&body_string(response).await);
}

#[tokio::test]
async fn callback_with_mismatched_state_cookie_is_rejected() {
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let app = router_with_auth(empty_state(), auth.clone());

    let login = app.clone().oneshot(get_request("/auth/login")).await.unwrap();
    let state = query_param(&location(&login), "state").unwrap();

    let response = app
        .oneshot(get_cookie(
            &format!("/auth/callback?code=code-1&state={state}"),
            "calc_login_state=ein-anderer-state",
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        auth.pending.len(),
        1,
        "ein fremdes state-Cookie darf den PendingLogin nicht verbrauchen"
    );
    assert_no_session_cookie(&response, "abweichendes state-Cookie");
    assert_login_state_cleared(&response, "abweichendes state-Cookie");
    detail_of(&body_string(response).await);
}

#[tokio::test]
async fn successful_callback_clears_login_state_cookie() {
    let oidc = Arc::new(FakeOidc::new());
    let auth = auth_state(oidc.clone());
    let app = router_with_auth(empty_state(), auth.clone());

    let login = app.clone().oneshot(get_request("/auth/login")).await.unwrap();
    let login_cookie = set_cookie(&login).expect("/auth/login muss das state-Cookie setzen");
    let url = location(&login);
    let state = query_param(&url, "state").unwrap();
    let nonce = query_param(&url, "nonce").unwrap();
    *oidc.access_token.lock().unwrap() = access_token(USER_SUB, &["user"]);
    *oidc.id_token.lock().unwrap() = Some(id_token(&nonce));

    let response = app
        .oneshot(get_cookie(
            &format!("/auth/callback?code=code-1&state={state}"),
            &cookie_pair(&login_cookie),
        ))
        .await
        .unwrap();

    assert!(
        response.status().is_redirection(),
        "erfolgreicher Callback muss weiterleiten, war {}",
        response.status()
    );
    assert_login_state_cleared(&response, "erfolgreicher Callback");
}

#[tokio::test]
async fn logout_clears_the_session_and_redirects_to_idp_end_session() {
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let mut session = session(USER_SUB, &["user"]);
    session.id_token = Some("id-token-1".to_string());
    let cookie = cookie_for(&auth, session);
    let app = router_with_auth(empty_state(), auth.clone());

    let response = app
        .oneshot(get_cookie("/auth/logout", &cookie))
        .await
        .unwrap();

    assert!(response.status().is_redirection());
    let url = location(&response);
    assert!(url.starts_with(&auth.config.end_session_endpoint), "{url}");
    assert!(url.contains("id_token_hint=id-token-1"), "{url}");
    let cleared = set_cookie(&response).expect("Logout muss das Cookie löschen");
    assert!(cleared.contains("Max-Age=0"), "{cleared}");
    assert!(auth.sessions.is_empty(), "Logout muss die Session entfernen");
}

// ---------------------------------------------------------------------
// Zugriffsschutz
// ---------------------------------------------------------------------

#[tokio::test]
async fn protected_routes_without_session_return_401_with_challenge() {
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let app = router_with_auth(empty_state(), auth);

    let requests = [
        ("GET /api/history", get_request("/api/history")),
        ("GET /api/results/{id}", get_request(&format!("/api/results/{OWN_DONE}"))),
        (
            "POST /api/calculate",
            Request::builder()
                .method("POST")
                .uri("/api/calculate")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{}"))
                .unwrap(),
        ),
        // Die OTLP-Routen liegen ebenfalls im sessiongeschützten Router.
        ("POST /otel/v1/traces", post_request("/otel/v1/traces")),
        ("POST /otel/v1/metrics", post_request("/otel/v1/metrics")),
        ("POST /otel/v1/logs", post_request("/otel/v1/logs")),
    ];

    for (label, request) in requests {
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{label}");
        let challenge = response
            .headers()
            .get(header::WWW_AUTHENTICATE)
            .unwrap_or_else(|| panic!("{label}: WWW-Authenticate fehlt"))
            .to_str()
            .unwrap()
            .to_string();
        assert!(challenge.starts_with("Bearer"), "{label}: {challenge}");
        detail_of(&body_string(response).await);
    }
}

#[tokio::test]
async fn tampered_signature_wrong_secret_and_unknown_session_are_rejected() {
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let valid_cookie = cookie_for(&auth, session(USER_SUB, &["user"]));
    let signed = valid_cookie.strip_prefix("calc_session=").unwrap();
    let (session_id, mac) = signed.rsplit_once('.').unwrap();
    assert!(!session_id.is_empty() && !mac.is_empty());

    let tampered = format!("calc_session=manipulierte-id.{mac}");
    let wrong_secret = format!(
        "calc_session={}",
        sign_session(b"ein-voellig-anderes-geheimnis-1234", session_id)
    );
    let unknown = format!(
        "calc_session={}",
        sign_session(&auth.config.session_secret, "unbekannte-session")
    );

    let reader = Arc::new(FakeHistory {
        user_entries: Vec::new(),
        admin_entries: Vec::new(),
        seen: Mutex::new(Vec::new()),
    });
    let app = router_with_auth(history_state(reader), auth);

    for (label, cookie) in [
        ("manipulierte Session-ID", tampered),
        ("fremdes Secret", wrong_secret),
        ("unbekannte Session", unknown),
    ] {
        let response = app
            .clone()
            .oneshot(get_cookie("/api/history", &cookie))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{label}");
        assert!(response.headers().get(header::WWW_AUTHENTICATE).is_some());
        detail_of(&body_string(response).await);
    }

    let response = app
        .oneshot(get_cookie("/api/history", &valid_cookie))
        .await
        .unwrap();
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "das unveränderte Cookie muss gültig bleiben"
    );
}

#[tokio::test]
async fn healthz_and_api_health_stay_open_without_session() {
    let mut state = empty_state();
    state.health = Some(Arc::new(FakeHealth {
        db: true,
        mq: true,
        collector: true,
    }));
    let app = router_with_auth(state, auth_state(Arc::new(FakeOidc::new())));

    let response = app.clone().oneshot(get_request("/healthz")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_string(response).await, "{\"status\":\"ok\"}");

    let response = app.oneshot(get_request("/api/health")).await.unwrap();
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "/api/health ist eine dokumentierte Ausnahme ohne Session"
    );
    let body = body_string(response).await;
    assert!(body.contains("\"status\":\"ok\""), "{body}");
}

// ---------------------------------------------------------------------
// /api/results/{id}: Rechte-Matrix und einheitliche 404
// ---------------------------------------------------------------------

fn results_fake() -> Arc<FakeResults> {
    let mut entries_map = HashMap::new();
    entries_map.insert(
        OWN_DONE.to_string(),
        StoredResult {
            entry: entry(OWN_DONE, "eigen"),
            owner: USER_SUB.to_string(),
            status: "done",
        },
    );
    entries_map.insert(
        OWN_TIMEOUT.to_string(),
        StoredResult {
            entry: entry(OWN_TIMEOUT, "eigener-timeout"),
            owner: USER_SUB.to_string(),
            status: "timeout",
        },
    );
    entries_map.insert(
        FOREIGN_DONE.to_string(),
        StoredResult {
            entry: entry(FOREIGN_DONE, "fremd"),
            owner: "user-2".to_string(),
            status: "done",
        },
    );
    entries_map.insert(
        FOREIGN_TIMEOUT.to_string(),
        StoredResult {
            entry: entry(FOREIGN_TIMEOUT, "fremder-timeout"),
            owner: "user-2".to_string(),
            status: "timeout",
        },
    );
    Arc::new(FakeResults {
        entries: entries_map,
        seen_owners: Mutex::new(Vec::new()),
    })
}

async fn get_result(app: &Router, cookie: &str, id: &str) -> (StatusCode, String) {
    let response = app
        .clone()
        .oneshot(get_cookie(&format!("/api/results/{id}"), cookie))
        .await
        .unwrap();
    let status = response.status();
    (status, body_string(response).await)
}

#[tokio::test]
async fn result_access_follows_owner_admin_and_timeout_matrix_with_uniform_404() {
    let fake = results_fake();
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let user_cookie = cookie_for(&auth, session(USER_SUB, &["user"]));
    let admin_cookie = cookie_for(&auth, session(ADMIN_SUB, &["admin"]));
    let app = router_with_auth(history_state(fake.clone()), auth);

    // Eigene Einträge jeder Art sind für den Eigentümer lesbar.
    for id in [OWN_DONE, OWN_TIMEOUT] {
        let (status, body) = get_result(&app, &user_cookie, id).await;
        assert_eq!(status, StatusCode::OK, "eigener Eintrag {id}");
        let expected = entry_json(&fake.entries[id].entry);
        assert_eq!(body, expected, "Erfolgsantwort in §3-Feldreihenfolge");
    }

    // Fremder done ist als admin lesbar.
    let (status, body) = get_result(&app, &admin_cookie, FOREIGN_DONE).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, entry_json(&fake.entries[FOREIGN_DONE].entry));

    // Jeder Fehlschlag ist dieselbe 404 ohne Existenz-Offenbarung.
    let cases = [
        ("fremder done als user", &user_cookie, FOREIGN_DONE),
        ("fremder timeout als user", &user_cookie, FOREIGN_TIMEOUT),
        ("fremder timeout als admin", &admin_cookie, FOREIGN_TIMEOUT),
        ("nicht vorhanden als user", &user_cookie, MISSING),
        ("nicht vorhanden als admin", &admin_cookie, MISSING),
        ("ungültige UUID als user", &user_cookie, "keine-uuid"),
    ];
    let mut bodies = Vec::new();
    for (label, cookie, id) in cases {
        let (status, body) = get_result(&app, cookie, id).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{label}");
        bodies.push(body);
    }
    for body in &bodies {
        assert_eq!(body, &bodies[0], "alle 404 müssen identisch sein: {body}");
        detail_of(body);
        for id in [FOREIGN_DONE, FOREIGN_TIMEOUT, MISSING] {
            assert!(
                !body.contains(id),
                "404 darf die angefragte ID nicht wiederholen: {body}"
            );
        }
    }

    // Der Eigentümer kommt aus der Session, nie aus dem Request.
    let request = Request::builder()
        .uri(format!("/api/results/{OWN_DONE}"))
        .header(header::COOKIE, &user_cookie)
        .header("x-owner-sub", ADMIN_SUB)
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let last = fake.seen_owners.lock().unwrap().last().cloned().unwrap();
    assert_eq!(last.sub, USER_SUB, "Client-Header darf owner nicht setzen");
    assert!(!last.is_admin);

    let seen = fake.seen_owners.lock().unwrap().clone();
    assert!(seen.iter().any(|owner| owner.sub == ADMIN_SUB && owner.is_admin));
    assert!(seen
        .iter()
        .any(|owner| owner.sub == USER_SUB && !owner.is_admin));
}

#[test]
fn result_query_encodes_owner_and_admin_status_rules() {
    // tokio-postgres serialisiert den sub als String; ohne die text-Zwischenstufe
    // scheitert die Bindung an uuid.
    assert!(RESULT_QUERY.contains("calculation_id = $1::text::uuid"));
    assert!(RESULT_QUERY.contains("owner_sub = $2"));
    assert!(RESULT_QUERY.contains("$3 AND status IN ('done', 'error')"));
    assert!(
        !RESULT_QUERY.contains("timeout"),
        "fremde timeout-Einträge dürfen für admin nie lesbar sein: {RESULT_QUERY}"
    );
}

// ---------------------------------------------------------------------
// Historie: user max. 10, admin Union max. 30
// ---------------------------------------------------------------------

async fn get_history(app: &Router, cookie: &str) -> (StatusCode, String) {
    let response = app
        .clone()
        .oneshot(get_cookie("/api/history", cookie))
        .await
        .unwrap();
    let status = response.status();
    (status, body_string(response).await)
}

#[tokio::test]
async fn history_returns_ten_for_user_and_thirty_for_admin_union() {
    let fake = Arc::new(FakeHistory {
        user_entries: entries(10, "user-"),
        admin_entries: entries(30, "admin-"),
        seen: Mutex::new(Vec::new()),
    });
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let user_cookie = cookie_for(&auth, session(USER_SUB, &["user"]));
    let admin_cookie = cookie_for(&auth, session(ADMIN_SUB, &["admin"]));
    let app = router_with_auth(history_state(fake.clone()), auth);

    let (status, body) = get_history(&app, &user_cookie).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body.matches("\"calculation_id\":").count(),
        10,
        "user sieht höchstens zehn Einträge: {body}"
    );

    let (status, body) = get_history(&app, &admin_cookie).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body.matches("\"calculation_id\":").count(),
        30,
        "admin sieht die Union, höchstens 30 Zeilen: {body}"
    );

    let seen = fake.seen.lock().unwrap().clone();
    assert_eq!(seen[0], HistoryOwner::new(USER_SUB, false));
    assert_eq!(seen[1], HistoryOwner::new(ADMIN_SUB, true));
}

#[test]
fn history_queries_cap_user_at_ten_and_admin_union_at_thirty() {
    assert!(HISTORY_USER_QUERY.contains("owner_sub = $1"));
    assert!(HISTORY_USER_QUERY.contains("LIMIT 10"));
    assert!(!HISTORY_USER_QUERY.contains("LIMIT 30"));
    assert!(HISTORY_ADMIN_QUERY.contains("PARTITION BY owner_sub"));
    assert!(HISTORY_ADMIN_QUERY.contains("rn <= 10"));
    assert!(HISTORY_ADMIN_QUERY.contains("LIMIT 30"));
}

#[tokio::test]
async fn history_without_reader_returns_503_with_verbatim_detail() {
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let cookie = cookie_for(&auth, session(USER_SUB, &["user"]));
    let app = router_with_auth(empty_state(), auth);

    let (status, body) = get_history(&app, &cookie).await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        detail_of(&body),
        "Historien-Reader ist noch nicht bereit."
    );
}

// ---------------------------------------------------------------------
// Token-Austausch und client_credentials
// ---------------------------------------------------------------------

#[tokio::test]
async fn calculate_exchanges_user_token_for_backend_token() {
    let oidc = Arc::new(FakeOidc::new());
    let auth = auth_state(oidc.clone());
    let mut session = session(USER_SUB, &["user"]);
    session.access_token = "user-access-token".to_string();
    let cookie = cookie_for(&auth, session);

    let backend = Arc::new(FakeBackend::default());
    let state = AppState {
        backend_client: Some(backend.clone()),
        result_reader: Some(Arc::new(FakeStreamReader)),
        ..empty_state()
    };
    let app = router_with_auth(state, auth);

    let response = app
        .oneshot(post_cookie(
            "/api/calculate",
            &cookie,
            "{\"operand_a\":\"1\",\"operator\":\"+\",\"operand_b\":\"2\"}",
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // Der IdP erhält den User-Token unverändert, damit er `sub` erhalten
    // kann; das Backend sieht den ausgetauschten Backend-Token.
    assert_eq!(
        *oidc.backend_subjects.lock().unwrap(),
        vec!["user-access-token".to_string()]
    );
    assert_eq!(
        *backend.authenticated_tokens.lock().unwrap(),
        vec!["backend-token".to_string()]
    );
    assert_eq!(
        *backend.plain_calls.lock().unwrap(),
        0,
        "mit Session darf nicht anonym gerechnet werden"
    );
    assert_eq!(
        *oidc.client_credential_calls.lock().unwrap(),
        0,
        "der Rechenpfad nutzt den Token-Exchange, nicht client_credentials"
    );
}

/// Lokaler Fake-IdP: zeichnet die Form-Bodies auf und liefert einen Token.
async fn token_endpoint(
    AxumState(seen): AxumState<Arc<Mutex<Vec<String>>>>,
    body: Bytes,
) -> Response {
    let body = String::from_utf8_lossy(&body).into_owned();
    seen.lock().unwrap().push(body.clone());
    let token = if body.contains("grant_type=client_credentials") {
        "service-token"
    } else {
        "backend-token"
    };
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        format!("{{\"access_token\":\"{token}\",\"token_type\":\"Bearer\",\"expires_in\":300}}"),
    )
        .into_response()
}

#[tokio::test(flavor = "multi_thread")]
async fn http_oidc_client_requests_token_exchange_and_client_credentials() {
    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/token", post(token_endpoint))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("lokaler IdP-Listener");
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let mut map = HashMap::new();
    map.insert("OIDC_ISSUER".to_string(), ISSUER.to_string());
    map.insert("OIDC_CLIENT_ID_BFF".to_string(), CLIENT_ID.to_string());
    map.insert("SESSION_SECRET".to_string(), SESSION_SECRET.to_string());
    map.insert(
        "OIDC_TOKEN_URL".to_string(),
        format!("http://{addr}/token"),
    );
    map.insert(
        "OIDC_CLIENT_SECRET_BFF".to_string(),
        "client-secret".to_string(),
    );
    map.insert("OIDC_AUDIENCE_BACKEND".to_string(), "backend".to_string());
    insert_required_uris(&mut map);
    let config = AuthConfig::from_map(&map).expect("Testkonfiguration");
    let client = HttpOidcClient::new(Arc::new(config)).expect("OIDC-Client");

    let exchanged = client
        .exchange_for_backend("user-access-token")
        .await
        .expect("Token-Exchange");
    assert_eq!(exchanged, "backend-token");

    let service = client.client_credentials().await.expect("client_credentials");
    assert_eq!(service, "service-token");

    let bodies = seen.lock().unwrap().clone();
    assert_eq!(bodies.len(), 2);

    let exchange = &bodies[0];
    let exchange_grant = form_encode("urn:ietf:params:oauth:grant-type:token-exchange");
    assert!(
        exchange.contains(&format!("grant_type={exchange_grant}")),
        "Token-Exchange muss den RFC-8693-Grant senden: {exchange}"
    );
    assert!(
        exchange.contains("subject_token=user-access-token"),
        "der User-Token muss unverändert als subject_token gehen: {exchange}"
    );
    assert!(
        exchange.contains(&format!("audience={}", form_encode("backend"))),
        "die angeforderte Audience ist backend: {exchange}"
    );
    assert!(exchange.contains("client_id=bff"));
    assert!(exchange.contains("client_secret=client-secret"));

    let credentials = &bodies[1];
    assert!(
        credentials.contains("grant_type=client_credentials"),
        "der Backend-Client nutzt client_credentials: {credentials}"
    );
    assert!(
        !credentials.contains("subject_token"),
        "client_credentials trägt keinen subject_token: {credentials}"
    );
    // Rauthy wertet bei client_credentials den RFC-8707-Parameter `resource`
    // aus und ignoriert `audience`.
    assert!(credentials.contains(&format!("resource={}", form_encode("backend"))));
    assert!(
        !credentials.contains("audience="),
        "client_credentials darf kein audience senden: {credentials}"
    );
}

// ---------------------------------------------------------------------
// Sicherheits-Review-Fixes (M1, M3, M4, M5, N4, N7, N9)
// ---------------------------------------------------------------------

/// M1: Fremde `timeout`-Eintraege sind in der Admin-Historie ausgefiltert,
/// eigene bleiben sichtbar. Die SQL-Konstante ist ohne PostgreSQL das
/// einzige beobachtbare Interface.
#[test]
fn admin_history_query_hides_foreign_timeouts_but_keeps_own() {
    for required in ["PARTITION BY owner_sub", "rn <= 10", "LIMIT 30"] {
        assert!(
            HISTORY_ADMIN_QUERY.contains(required),
            "Admin-Historie verliert ihre Begrenzung {required}: {HISTORY_ADMIN_QUERY}"
        );
    }
    let filter = "WHERE owner_sub = $1 OR status <> 'timeout'";
    assert!(
        HISTORY_ADMIN_QUERY.contains(filter),
        "Admin-Historie muss fremde Timeouts filtern und eigene behalten: {HISTORY_ADMIN_QUERY}"
    );
    let own = HISTORY_ADMIN_QUERY.find("owner_sub = $1").unwrap();
    let timeout = HISTORY_ADMIN_QUERY.find("status <> 'timeout'").unwrap();
    assert!(
        own < timeout,
        "die eigene Historie muss vor der Timeout-Bedingung stehen (OR)"
    );

    // Die Sichtbarkeit filtert im inneren SELECT vor dem Ranking. Nach dem
    // Ranking wuerden fremde Timeouts einen der zehn Plaetze je Nutzer belegen
    // und aeltere lesbare Eintraege verdraengen (history_admin.sql).
    let filter_pos = HISTORY_ADMIN_QUERY.find(filter).unwrap();
    let ranked = HISTORY_ADMIN_QUERY
        .find(") AS ranked")
        .expect("Unterabfrage ranked fehlt");
    let cap = HISTORY_ADMIN_QUERY
        .find("WHERE rn <= 10")
        .expect("Cap rn <= 10 fehlt");
    assert!(
        filter_pos < ranked,
        "der Sichtbarkeitsfilter muss vor dem Ranking stehen: {HISTORY_ADMIN_QUERY}"
    );
    assert!(
        cap > ranked,
        "rn <= 10 muss nach dem Ranking im aeusseren SELECT stehen: {HISTORY_ADMIN_QUERY}"
    );
    assert!(
        !HISTORY_ADMIN_QUERY.contains("rn <= 10 AND"),
        "der Sichtbarkeitsfilter darf nicht mit dem Cap verknuepft sein: {HISTORY_ADMIN_QUERY}"
    );
}

fn internal_history_error() -> HistoryError {
    HistoryError::new(
        "intern: Verbindung zu postgres://app:streng-geheim@db fehlgeschlagen".to_string(),
    )
}

/// DB-Fehler in allen drei Lesepfaden.
struct FakeFailingHistory;

#[async_trait]
impl HistoryReader for FakeFailingHistory {
    async fn latest(&self) -> Result<Vec<HistoryEntry>, HistoryError> {
        Err(internal_history_error())
    }

    async fn latest_for(
        &self,
        _owner: &HistoryOwner,
        _traceparent: Option<&TraceParent>,
    ) -> Result<Vec<HistoryEntry>, HistoryError> {
        Err(internal_history_error())
    }

    async fn find_result(
        &self,
        _calculation_id: &str,
        _owner: &HistoryOwner,
    ) -> Result<Option<HistoryEntry>, HistoryError> {
        Err(internal_history_error())
    }
}

/// N4: Ein DB-Fehler wird als generische 503 beantwortet; interne Details
/// (Verbindungsdaten, Passwort) gelangen nicht in die Antwort.
#[tokio::test]
async fn database_errors_return_generic_503_without_internal_details() {
    let auth = auth_state(Arc::new(FakeOidc::new()));
    let cookie = cookie_for(&auth, session(USER_SUB, &["user"]));
    let app = router_with_auth(history_state(Arc::new(FakeFailingHistory)), auth);

    let response = app
        .clone()
        .oneshot(get_cookie("/api/history", &cookie))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = body_string(response).await;
    assert_eq!(detail_of(&body), "Der Verlauf ist derzeit nicht verfügbar.");
    for leaked in ["postgres", "streng-geheim", "intern"] {
        assert!(!body.contains(leaked), "Antwort verraet {leaked}: {body}");
    }

    let response = app
        .oneshot(get_cookie(&format!("/api/results/{OWN_DONE}"), &cookie))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = body_string(response).await;
    assert_eq!(detail_of(&body), "Der Einzelabruf ist derzeit nicht verfügbar.");
    for leaked in ["postgres", "streng-geheim", "intern"] {
        assert!(!body.contains(leaked), "Antwort verraet {leaked}: {body}");
    }
}

/// N7: Die Debug-Ausgaben von Session, TokenSet und Authenticated enthalten
/// keine Tokens, aber die Praesenz-Angabe.
#[test]
fn debug_output_of_session_token_set_and_authenticated_redacts_tokens() {
    let session = Session {
        sub: USER_SUB.to_string(),
        name: "User Eins".to_string(),
        roles: vec!["user".to_string()],
        access_token: "access-geheim".to_string(),
        refresh_token: Some("refresh-geheim".to_string()),
        id_token: Some("id-geheim".to_string()),
        expires_at: 1,
    };
    let text = format!("{session:?}");
    for secret in ["access-geheim", "refresh-geheim", "id-geheim"] {
        assert!(
            !text.contains(secret),
            "Session-Debug darf kein Token im Klartext zeigen"
        );
    }
    assert!(text.contains("<gesetzt>"), "Praesenz-Angabe fehlt");

    let tokens = TokenSet {
        access_token: "access-geheim".to_string(),
        refresh_token: Some("refresh-geheim".to_string()),
        id_token: Some("id-geheim".to_string()),
        expires_in: 300,
    };
    let text = format!("{tokens:?}");
    for secret in ["access-geheim", "refresh-geheim", "id-geheim"] {
        assert!(
            !text.contains(secret),
            "TokenSet-Debug darf kein Token im Klartext zeigen"
        );
    }
    assert!(text.contains("300"), "expires_in fehlt");

    let authenticated = Authenticated {
        identity: Identity {
            sub: USER_SUB.to_string(),
            name: "User Eins".to_string(),
            roles: vec!["user".to_string()],
        },
        access_token: "access-geheim".to_string(),
    };
    let text = format!("{authenticated:?}");
    assert!(
        !text.contains("access-geheim"),
        "Authenticated-Debug darf das Access-Token nicht zeigen"
    );
    assert!(text.contains(USER_SUB), "die Identitaet bleibt sichtbar");
    assert!(text.contains("<gesetzt>"), "Praesenz-Angabe fehlt");
}

/// M3: Ein abgelaufener Token wird erneuert, und die Claims des neuen Tokens
/// ersetzen die veralteten Rollen der Session.
#[tokio::test]
async fn refresh_adopts_roles_from_renewed_access_token() {
    let oidc = Arc::new(FakeOidc::new());
    *oidc.refresh_result.lock().unwrap() = Some(TokenSet {
        access_token: access_token(USER_SUB, &["admin"]),
        refresh_token: None,
        id_token: None,
        expires_in: 300,
    });
    let auth = auth_state(oidc);
    let mut expired = session(USER_SUB, &["user"]);
    expired.expires_at = 0;
    expired.refresh_token = Some("refresh-1".to_string());
    let (cookie, id) = cookie_and_id_for(&auth, expired);

    let fake = Arc::new(FakeHistory {
        user_entries: entries(1, "user-"),
        admin_entries: entries(1, "admin-"),
        seen: Mutex::new(Vec::new()),
    });
    let app = router_with_auth(history_state(fake.clone()), auth.clone());

    let response = app
        .oneshot(get_cookie("/api/history", &cookie))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let seen = fake.seen.lock().unwrap().clone();
    assert_eq!(
        seen[0],
        HistoryOwner::new(USER_SUB, true),
        "die erneuerte Admin-Rolle muss den Request erreichen"
    );
    let stored = auth.sessions.get(&id).expect("Session bleibt gespeichert");
    assert_eq!(stored.roles, vec!["admin".to_string()]);
    assert!(
        !stored.roles.iter().any(|role| role == "user"),
        "die veraltete Rolle muss ersetzt, nicht ergaenzt werden"
    );
}

/// M4: Ein ausgetauschter Backend-Token mit fremdem Subjekt oder fremder
/// Audience wird abgelehnt, bevor das Backend aufgerufen wird.
#[tokio::test]
async fn calculate_rejects_exchanged_token_with_foreign_subject_or_audience() {
    let oidc = Arc::new(FakeOidc::new());
    let auth = auth_state(oidc.clone());
    let cookie = cookie_for(&auth, session(USER_SUB, &["user"]));
    let backend = Arc::new(FakeBackend::default());
    let state = AppState {
        backend_client: Some(backend.clone()),
        result_reader: Some(Arc::new(FakeStreamReader)),
        ..empty_state()
    };
    let app = router_with_auth(state, auth);

    let request_body = "{\"operand_a\":\"1\",\"operator\":\"+\",\"operand_b\":\"2\"}";
    for (label, token) in [
        ("fremdes Subjekt", backend_token("user-2", "backend")),
        ("fremde Audience", backend_token(USER_SUB, "frontend")),
    ] {
        *oidc.backend_token.lock().unwrap() = token;
        let response = app
            .clone()
            .oneshot(post_cookie("/api/calculate", &cookie, request_body))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY, "{label}");
        let body = body_string(response).await;
        assert!(
            body.contains("ungültigen Token"),
            "{label}: Meldung fehlt: {body}"
        );
        detail_of(&body);
    }

    assert!(
        backend.authenticated_tokens.lock().unwrap().is_empty(),
        "ein ungueltiger Token darf das Backend nie erreichen"
    );
    assert_eq!(*backend.plain_calls.lock().unwrap(), 0);
}

/// Endpunkt der Introspektion; die Antwort ist per Mutex steuerbar.
async fn introspection_endpoint(AxumState(body): AxumState<Arc<Mutex<String>>>) -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        body.lock().unwrap().clone(),
    )
        .into_response()
}

/// N9: Eine aktive Introspektions-Antwort ohne (oder mit leerem) `sub` ist
/// ein Fehler; eine inaktive Antwort ohne sub bleibt gueltig.
#[tokio::test(flavor = "multi_thread")]
async fn http_oidc_client_rejects_active_introspection_without_sub() {
    let body = Arc::new(Mutex::new(String::new()));
    let app = Router::new()
        .route("/introspect", post(introspection_endpoint))
        .with_state(body.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("lokaler IdP-Listener");
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let mut map = HashMap::new();
    map.insert("OIDC_ISSUER".to_string(), ISSUER.to_string());
    map.insert("OIDC_CLIENT_ID_BFF".to_string(), CLIENT_ID.to_string());
    map.insert("SESSION_SECRET".to_string(), SESSION_SECRET.to_string());
    map.insert(
        "OIDC_INTROSPECTION_URL".to_string(),
        format!("http://{addr}/introspect"),
    );
    insert_required_uris(&mut map);
    let config = AuthConfig::from_map(&map).expect("Testkonfiguration");
    let client = HttpOidcClient::new(Arc::new(config)).expect("OIDC-Client");

    for missing in ["{\"active\":true}", "{\"active\":true,\"sub\":\"   \"}"] {
        *body.lock().unwrap() = missing.to_string();
        let err = client
            .introspect("opaker-token")
            .await
            .expect_err("aktive Antwort ohne sub muss scheitern");
        assert!(
            err.to_string().contains("sub-Claim"),
            "Fehler nennt nicht den sub-Claim: {err}"
        );
    }

    *body.lock().unwrap() = "{\"active\":false}".to_string();
    let inactive = client.introspect("opaker-token").await.expect("inaktiv ist gueltig");
    assert!(!inactive.active);
    assert_eq!(inactive.sub, None);

    *body.lock().unwrap() = "{\"active\":true,\"sub\":\"user-1\"}".to_string();
    let active = client.introspect("opaker-token").await.expect("aktiver Token mit sub");
    assert!(active.active);
    assert_eq!(active.sub.as_deref(), Some("user-1"));
}

/// Token-Endpunkt, der die Form-Bodies aufzeichnet und einen Collector-Token liefert.
async fn collector_token_endpoint(
    AxumState(seen): AxumState<Arc<Mutex<Vec<String>>>>,
    body: Bytes,
) -> Response {
    seen.lock()
        .unwrap()
        .push(String::from_utf8_lossy(&body).into_owned());
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        "{\"access_token\":\"collector-token\",\"token_type\":\"Bearer\",\"expires_in\":300}",
    )
        .into_response()
}

/// M5: Der Collector-Token wird per `client_credentials` mit der
/// RFC-8707-Ressource `otlp-collector` und dem Collector-Client angefordert.
#[tokio::test(flavor = "multi_thread")]
async fn http_oidc_client_requests_collector_token_with_client_credentials() {
    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/token", post(collector_token_endpoint))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("lokaler IdP-Listener");
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let mut map = HashMap::new();
    map.insert("OIDC_ISSUER".to_string(), ISSUER.to_string());
    map.insert("OIDC_CLIENT_ID_BFF".to_string(), CLIENT_ID.to_string());
    map.insert("SESSION_SECRET".to_string(), SESSION_SECRET.to_string());
    map.insert("OIDC_TOKEN_URL".to_string(), format!("http://{addr}/token"));
    map.insert(
        "OIDC_COLLECTOR_CLIENT_ID".to_string(),
        "collector".to_string(),
    );
    map.insert(
        "OIDC_COLLECTOR_CLIENT_SECRET".to_string(),
        "collector-secret".to_string(),
    );
    map.insert(
        "OIDC_AUDIENCE_COLLECTOR".to_string(),
        "otlp-collector".to_string(),
    );
    insert_required_uris(&mut map);
    let config = AuthConfig::from_map(&map).expect("Testkonfiguration");
    let client = HttpOidcClient::new(Arc::new(config)).expect("OIDC-Client");

    assert_eq!(client.collector_token().await.expect("Collector-Token"), "collector-token");
    let bodies = seen.lock().unwrap().clone();
    assert_eq!(bodies.len(), 1);
    let body = &bodies[0];
    for expected in [
        "grant_type=client_credentials",
        // RFC 8707: Rauthy liest bei client_credentials `resource`, nicht
        // das nicht standardisierte `audience`.
        "resource=otlp-collector",
        "client_id=collector",
        "client_secret=collector-secret",
    ] {
        assert!(body.contains(expected), "Collector-Request ohne {expected}: {body}");
    }

    // Ohne Collector-Client-ID ist der Token nicht beschaffbar; der Fehler
    // wird gemeldet statt still einen leeren Bearer zu senden.
    let mut incomplete = HashMap::new();
    incomplete.insert("OIDC_ISSUER".to_string(), ISSUER.to_string());
    incomplete.insert("OIDC_CLIENT_ID_BFF".to_string(), CLIENT_ID.to_string());
    incomplete.insert("SESSION_SECRET".to_string(), SESSION_SECRET.to_string());
    insert_required_uris(&mut incomplete);
    let config = AuthConfig::from_map(&incomplete).expect("Testkonfiguration");
    let client = HttpOidcClient::new(Arc::new(config)).expect("OIDC-Client");
    let err = client.collector_token().await.expect_err("ohne Client-ID Fehler");
    assert!(err.to_string().contains("OIDC_COLLECTOR_CLIENT_ID"));
}

/// OF-33.9.13: Die Authorize-URL bindet den Code per RFC 8707 an die
/// Frontend-Audience (`resource=frontend`), damit der Code-Austausch
/// dieselbe Ressource anfordern kann.
#[test]
fn authorization_url_requests_frontend_resource() {
    let mut map = HashMap::new();
    map.insert("OIDC_ISSUER".to_string(), ISSUER.to_string());
    map.insert("OIDC_CLIENT_ID_BFF".to_string(), CLIENT_ID.to_string());
    map.insert("SESSION_SECRET".to_string(), SESSION_SECRET.to_string());
    insert_required_uris(&mut map);
    let config = AuthConfig::from_map(&map).expect("minimale Konfiguration ist vollständig");

    let state = random_hex(8);
    let nonce = random_hex(16);
    let challenge = random_hex(16);
    let url = authorization_url(&config, &state, &nonce, &challenge);

    assert!(
        url.contains(&format!("resource={}", form_encode("frontend"))),
        "die Authorize-URL muss die Frontend-Ressource anfordern: {url}"
    );
    assert!(
        !url.contains("audience="),
        "die Authorize-URL nutzt `resource`, nicht `audience`: {url}"
    );
}

/// OF-33.9.13: Der Code-Austausch wiederholt das bei `authorize` angeforderte
/// `resource=frontend`; sonst traegt der Access-Token keine Frontend-Audience
/// und `validate_claims` weist ihn ab.
#[tokio::test(flavor = "multi_thread")]
async fn http_oidc_client_exchanges_code_with_frontend_resource() {
    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/token", post(token_endpoint))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("lokaler IdP-Listener");
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let mut map = HashMap::new();
    map.insert("OIDC_ISSUER".to_string(), ISSUER.to_string());
    map.insert("OIDC_CLIENT_ID_BFF".to_string(), CLIENT_ID.to_string());
    map.insert("SESSION_SECRET".to_string(), SESSION_SECRET.to_string());
    map.insert("OIDC_TOKEN_URL".to_string(), format!("http://{addr}/token"));
    insert_required_uris(&mut map);
    let config = AuthConfig::from_map(&map).expect("Testkonfiguration");
    let client = HttpOidcClient::new(Arc::new(config)).expect("OIDC-Client");

    let tokens = client
        .exchange_code("code-1", "verifier-1")
        .await
        .expect("Code-Austausch");
    assert_eq!(tokens.access_token, "backend-token");

    let bodies = seen.lock().unwrap().clone();
    assert_eq!(bodies.len(), 1);
    let body = &bodies[0];
    for expected in [
        "grant_type=authorization_code",
        "code=code-1",
        "code_verifier=verifier-1",
        "resource=frontend",
        "client_id=bff",
    ] {
        assert!(
            body.contains(expected),
            "Code-Austausch ohne {expected}: {body}"
        );
    }
    assert!(
        !body.contains("audience="),
        "Code-Austausch darf kein audience senden: {body}"
    );
}

// ---------------------------------------------------------------------
// Endpunkt-Defaults (OF-33.9.13)
// ---------------------------------------------------------------------

/// Ohne gesetzte `OIDC_*_URL`-Variablen leiten alle Endpunkte vom Issuer ab
/// und tragen das Rauthy-Pfadpraefix `/auth/v1/oidc/...`. Exakte Gleichheit,
/// damit ein alter Pfad (`/auth/v1/token`) auffliegt.
#[test]
fn oidc_endpoint_defaults_use_auth_v1_oidc_paths() {
    let mut map = HashMap::new();
    map.insert("OIDC_ISSUER".to_string(), ISSUER.to_string());
    map.insert("OIDC_CLIENT_ID_BFF".to_string(), CLIENT_ID.to_string());
    map.insert("SESSION_SECRET".to_string(), SESSION_SECRET.to_string());
    insert_required_uris(&mut map);

    let config = AuthConfig::from_map(&map).expect("minimale Konfiguration ist vollständig");

    for (label, actual, suffix) in [
        ("Authorization", &config.authorization_endpoint, "oidc/authorize"),
        ("Token", &config.token_endpoint, "oidc/token"),
        ("Introspektion", &config.introspection_endpoint, "oidc/introspect"),
        ("Logout", &config.end_session_endpoint, "oidc/logout"),
    ] {
        assert_eq!(
            actual,
            &format!("{ISSUER}{suffix}"),
            "{label}-Default muss unter /auth/v1/oidc/ liegen"
        );
    }
}

/// Beide Redirect-URIs sind Pflicht: ein fehlender Wert ist ein
/// Konfigurationsfehler mit dem Variablennamen, kein stiller 8140-Default.
#[test]
fn auth_config_requires_both_redirect_uris() {
    for missing in ["OIDC_REDIRECT_URI", "OIDC_POST_LOGOUT_REDIRECT_URI"] {
        let mut map = HashMap::new();
        map.insert("OIDC_ISSUER".to_string(), ISSUER.to_string());
        map.insert("OIDC_CLIENT_ID_BFF".to_string(), CLIENT_ID.to_string());
        map.insert("SESSION_SECRET".to_string(), SESSION_SECRET.to_string());
        insert_required_uris(&mut map);
        map.remove(missing);

        let err = AuthConfig::from_map(&map)
            .expect_err("fehlende Pflicht-URI hätte abgelehnt werden müssen");
        assert!(
            err.to_string().contains(missing),
            "Fehler nennt {missing} nicht: {err}"
        );
    }
}
