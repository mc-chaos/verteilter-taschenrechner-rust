//! BFF-Authentifizierung des Frontends (`calc_frontend::auth`).
//!
//! Das Frontend ist der Backend-for-Frontend des Browsers
//! (docs/design-auth.md Abschnitt 4): Login laeuft ausschliesslich ueber die
//! IdP-Seite (Authorization Code + PKCE mit `state` und `nonce`), der
//! Callback tauscht den Code, prueft den Access-Token und legt eine Session an
//! (Cookie mit `HttpOnly`, `Secure`, `SameSite`). Das Access-Token bleibt nur
//! im Speicher (`session::SessionStore`).
//!
//! Die Signatur des Tokens verifiziert der IdP per Token-Introspektion
//! (RFC 7662); das BFF dekodiert die Claims zusaetzlich, um `iss`, `exp`,
//! `aud` und den Typ `at+jwt` zu erzwingen und ein `id_token` als
//! Bearer-Token abzulehnen (docs/SPECS.md §15, FR-02).
//!
//! Fuer Aufrufe zum Backend tauscht das Frontend den User-Token per
//! Token-Exchange (RFC 8693) gegen einen Token mit Audience `backend`; `sub`
//! bleibt erhalten und wird vom Backend serverseitig zum Eigentuemer
//! (docs/fine-concept-auth.md Abschnitt 9.2).

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::extract::{Extension, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use serde_json::{json, Value};

use crate::session::{
    base64url_decode, code_challenge, code_verifier, login_state_clear_cookie, login_state_cookie,
    login_state_set_cookie, random_token, session_clear_cookie, session_cookie, session_set_cookie,
    sign_session, unix_now, verify_session, PendingLogin, PendingLogins, Session, SessionStore,
    PENDING_LOGIN_TTL_SECS,
};

/// Vorgabe fuer den Rollen-Claim.
pub const DEFAULT_ROLES_CLAIM: &str = "roles";
/// Vorgabe fuer den Anzeigenamen.
pub const DEFAULT_NAME_CLAIM: &str = "preferred_username";
/// Vorgabe fuer die eigene Audience des BFF.
pub const DEFAULT_FRONTEND_AUDIENCE: &str = "frontend";
/// Vorgabe fuer die Audience des Backends.
pub const DEFAULT_BACKEND_AUDIENCE: &str = "backend";
/// Vorgabe fuer die Gueltigkeitsdauer eines Tokens, wenn `expires_in` fehlt.
const DEFAULT_EXPIRES_IN_SECS: u64 = 300;
/// Obergrenze des aus einer IdP-Fehlerantwort uebernommenen Textes.
const IDP_ERROR_TEXT_LIMIT: usize = 512;
/// Grant-Typ des Token-Exchange (RFC 8693).
const TOKEN_EXCHANGE_GRANT: &str = "urn:ietf:params:oauth:grant-type:token-exchange";
/// Token-Typ des Token-Exchange (RFC 8693).
const ACCESS_TOKEN_TYPE_URN: &str = "urn:ietf:params:oauth:token-type:access_token";
/// Header-Typ eines OIDC-Access-Tokens (RFC 9068).
const ACCESS_TOKEN_HEADER_TYPE: &str = "at+jwt";

// -------------------------------------------------------------------------
// Konfiguration
// -------------------------------------------------------------------------

/// Konfiguration der BFF-Authentifizierung.
///
/// Alle Werte kommen aus der Umgebung; Secrets stehen nur in
/// `config/local-secrets.conf` (docs/SPECS.md §6).
#[derive(Clone)]
pub struct AuthConfig {
    /// Erwarteter Issuer, endet auf `/`.
    pub issuer: String,
    /// Autorisations-Endpunkt des IdP.
    pub authorization_endpoint: String,
    /// Token-Endpunkt des IdP.
    pub token_endpoint: String,
    /// Introspektions-Endpunkt des IdP.
    pub introspection_endpoint: String,
    /// Logout-Endpunkt des IdP (RP-initiiert).
    pub end_session_endpoint: String,
    /// Client-ID des BFF.
    pub client_id: String,
    /// Client-Secret des BFF, falls der Client vertraulich ist.
    pub client_secret: Option<String>,
    /// Redirect-URI des BFF-Callbacks.
    pub redirect_uri: String,
    /// Ziel nach dem Logout.
    pub post_logout_redirect_uri: String,
    /// Angeforderte Scopes.
    pub scopes: String,
    /// Erwartete eigene Audience.
    pub audience: String,
    /// Audience des Backends fuer den Token-Exchange.
    pub backend_audience: String,
    /// Claim-Name der Rollen.
    pub roles_claim: String,
    /// Claim-Name des Anzeigenamens.
    pub name_claim: String,
    /// Schluessel zur Cookie-Signatur; nur aus der Umgebung.
    pub session_secret: Vec<u8>,
    /// Optionaler Pfad zur CA-Root (PEM) fuer das interne HTTPS des IdP.
    pub ca_cert_path: Option<String>,
    /// `Secure`-Attribut des Session-Cookies.
    pub cookie_secure: bool,
    /// Lebensdauer des Session-Cookies in Sekunden.
    pub session_ttl_secs: u64,
    /// Vorlauf in Sekunden, ab dem stumm refresht wird.
    pub refresh_skew_secs: u64,
    /// Audience des OTLP-Collectors (`otlp-collector`).
    pub collector_audience: String,
    /// Client-ID für den Collector-Token (`client_credentials`).
    pub collector_client_id: Option<String>,
    /// Client-Secret für den Collector-Token.
    pub collector_client_secret: Option<String>,
}

impl fmt::Debug for AuthConfig {
    /// Zeigt alle Felder ausser dem Session-Secret.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthConfig")
            .field("issuer", &self.issuer)
            .field("authorization_endpoint", &self.authorization_endpoint)
            .field("token_endpoint", &self.token_endpoint)
            .field("introspection_endpoint", &self.introspection_endpoint)
            .field("end_session_endpoint", &self.end_session_endpoint)
            .field("client_id", &self.client_id)
            .field(
                "client_secret",
                &self.client_secret.as_ref().map(|_| "<gesetzt>"),
            )
            .field("redirect_uri", &self.redirect_uri)
            .field("post_logout_redirect_uri", &self.post_logout_redirect_uri)
            .field("scopes", &self.scopes)
            .field("audience", &self.audience)
            .field("backend_audience", &self.backend_audience)
            .field("roles_claim", &self.roles_claim)
            .field("name_claim", &self.name_claim)
            .field("session_secret", &"<gesetzt>")
            .field("ca_cert_path", &self.ca_cert_path)
            .field("cookie_secure", &self.cookie_secure)
            .field("session_ttl_secs", &self.session_ttl_secs)
            .field("refresh_skew_secs", &self.refresh_skew_secs)
            .field("collector_audience", &self.collector_audience)
            .field(
                "collector_client_id",
                &self.collector_client_id.as_ref().map(|_| "<gesetzt>"),
            )
            .field(
                "collector_client_secret",
                &self.collector_client_secret.as_ref().map(|_| "<gesetzt>"),
            )
            .finish()
    }
}

impl AuthConfig {
    /// Baut die Konfiguration aus einer Map mit den Umgebungsvariablen-Namen.
    ///
    /// Pflicht sind `OIDC_ISSUER`, `OIDC_CLIENT_ID_BFF`, `OIDC_REDIRECT_URI`,
    /// `OIDC_POST_LOGOUT_REDIRECT_URI` und `SESSION_SECRET`; alle anderen
    /// Werte haben dokumentierte Vorgaben.
    pub fn from_map(map: &HashMap<String, String>) -> Result<Self, AuthError> {
        let issuer = required(map, "OIDC_ISSUER")?;
        let issuer = if issuer.ends_with('/') {
            issuer
        } else {
            format!("{issuer}/")
        };
        let client_id = required(map, "OIDC_CLIENT_ID_BFF")?;
        let session_secret = required(map, "SESSION_SECRET")?;
        if session_secret.len() < 32 {
            return Err(AuthError::new(
                "SESSION_SECRET muss mindestens 32 Zeichen lang sein.",
            ));
        }
        let endpoint = |key: &str, suffix: &str| {
            map.get(key)
                .cloned()
                .unwrap_or_else(|| format!("{issuer}{suffix}"))
        };
        let flag = |key: &str, default: bool| match map.get(key) {
            Some(value) => matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes"
            ),
            None => default,
        };
        let number = |key: &str, default: u64| match map.get(key) {
            Some(value) => value.trim().parse::<u64>().map_err(|_| {
                AuthError::new(format!("{key} ist keine nicht-negative Ganzzahl: {value}"))
            }),
            None => Ok(default),
        };

        let authorization_endpoint = endpoint("OIDC_AUTHORIZE_URL", "oidc/authorize");
        let token_endpoint = endpoint("OIDC_TOKEN_URL", "oidc/token");
        let introspection_endpoint = endpoint("OIDC_INTROSPECTION_URL", "oidc/introspect");
        let end_session_endpoint = endpoint("OIDC_END_SESSION_URL", "oidc/logout");
        let cookie_secure = flag("SESSION_COOKIE_SECURE", true);
        let session_ttl_secs = number("SESSION_TTL_SECS", 3600)?;
        let refresh_skew_secs = number("SESSION_REFRESH_SKEW_SECS", 30)?;

        Ok(Self {
            issuer,
            authorization_endpoint,
            token_endpoint,
            introspection_endpoint,
            end_session_endpoint,
            client_id,
            client_secret: map.get("OIDC_CLIENT_SECRET_BFF").cloned(),
            redirect_uri: required(map, "OIDC_REDIRECT_URI")?,
            post_logout_redirect_uri: required(map, "OIDC_POST_LOGOUT_REDIRECT_URI")?,
            scopes: map
                .get("OIDC_SCOPES")
                .cloned()
                .unwrap_or_else(|| "openid profile email".to_string()),
            audience: map
                .get("OIDC_AUDIENCE_FRONTEND")
                .cloned()
                .unwrap_or_else(|| DEFAULT_FRONTEND_AUDIENCE.to_string()),
            backend_audience: map
                .get("OIDC_AUDIENCE_BACKEND")
                .cloned()
                .unwrap_or_else(|| DEFAULT_BACKEND_AUDIENCE.to_string()),
            roles_claim: map
                .get("OIDC_ROLES_CLAIM")
                .cloned()
                .unwrap_or_else(|| DEFAULT_ROLES_CLAIM.to_string()),
            name_claim: map
                .get("OIDC_NAME_CLAIM")
                .cloned()
                .unwrap_or_else(|| DEFAULT_NAME_CLAIM.to_string()),
            session_secret: session_secret.into_bytes(),
            ca_cert_path: map
                .get("OIDC_CA_CERT_PATH")
                .map(|path| path.trim().to_string())
                .filter(|path| !path.is_empty()),
            cookie_secure,
            session_ttl_secs,
            refresh_skew_secs,
            collector_audience: map
                .get("OIDC_AUDIENCE_COLLECTOR")
                .cloned()
                .unwrap_or_else(|| "otlp-collector".to_string()),
            collector_client_id: map.get("OIDC_COLLECTOR_CLIENT_ID").cloned(),
            collector_client_secret: map.get("OIDC_COLLECTOR_CLIENT_SECRET").cloned(),
        })
    }

    /// Baut die Konfiguration aus der Prozessumgebung.
    pub fn from_env() -> Result<Self, AuthError> {
        let keys = [
            "OIDC_ISSUER",
            "OIDC_AUTHORIZE_URL",
            "OIDC_TOKEN_URL",
            "OIDC_INTROSPECTION_URL",
            "OIDC_END_SESSION_URL",
            "OIDC_CLIENT_ID_BFF",
            "OIDC_CLIENT_SECRET_BFF",
            "OIDC_REDIRECT_URI",
            "OIDC_POST_LOGOUT_REDIRECT_URI",
            "OIDC_SCOPES",
            "OIDC_AUDIENCE_FRONTEND",
            "OIDC_AUDIENCE_BACKEND",
            "OIDC_ROLES_CLAIM",
            "OIDC_NAME_CLAIM",
            "SESSION_SECRET",
            "OIDC_CA_CERT_PATH",
            "SESSION_COOKIE_SECURE",
            "SESSION_TTL_SECS",
            "SESSION_REFRESH_SKEW_SECS",
            "OIDC_AUDIENCE_COLLECTOR",
            "OIDC_COLLECTOR_CLIENT_ID",
            "OIDC_COLLECTOR_CLIENT_SECRET",
        ];
        let mut map = HashMap::new();
        for key in keys {
            if let Ok(value) = std::env::var(key) {
                map.insert(key.to_string(), value);
            }
        }
        Self::from_map(&map)
    }
}

fn required(map: &HashMap<String, String>, key: &str) -> Result<String, AuthError> {
    map.get(key)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AuthError::new(format!("Die Umgebungsvariable {key} fehlt.")))
}

// -------------------------------------------------------------------------
// Fehler
// -------------------------------------------------------------------------

/// Fehler der BFF-Authentifizierung mit deutscher Meldung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthError {
    message: String,
}

impl AuthError {
    /// Erzeugt einen Fehler mit deutscher Meldung.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AuthError {}

// -------------------------------------------------------------------------
// Identitaet und Claims
// -------------------------------------------------------------------------

/// Gepruefte Identitaet eines angemeldeten Nutzers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// Autoritativer Subjekt-Claim.
    pub sub: String,
    /// Anzeigename, nur fuer die Darstellung.
    pub name: String,
    /// Rollen aus dem Token (`admin`, `user`, ...).
    pub roles: Vec<String>,
}

impl Identity {
    /// `true`, wenn die Rolle `admin` im Token steht.
    pub fn is_admin(&self) -> bool {
        self.roles.iter().any(|role| role == "admin")
    }

    /// `true`, wenn die Rolle `user` im Token steht.
    pub fn is_user(&self) -> bool {
        self.roles.iter().any(|role| role == "user")
    }
}

/// Identitaet plus Access-Token, wie sie die Middleware in die
/// Request-Extensions legt. Das Token bleibt damit im Speicher.
#[derive(Clone, PartialEq, Eq)]
pub struct Authenticated {
    /// Gepruefte Identitaet.
    pub identity: Identity,
    /// Access-Token fuer Token-Exchange und Weitergabe.
    pub access_token: String,
}

impl fmt::Debug for Authenticated {
    /// Redigiert das Access-Token.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Authenticated")
            .field("identity", &self.identity)
            .field("access_token", &"<gesetzt>")
            .finish()
    }
}

/// Dekodierte Claims eines Access-Tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessClaims {
    /// Subjekt-Claim.
    pub sub: String,
    /// Anzeigename (Claim `name_claim`, sonst `sub`).
    pub name: String,
    /// Rollen aus dem Rollen-Claim.
    pub roles: Vec<String>,
    /// Issuer.
    pub issuer: String,
    /// Audiences.
    pub audiences: Vec<String>,
    /// Ablaufzeit als Unix-Zeit.
    pub expires_at: u64,
}

impl AccessClaims {
    /// Baut die Identitaet aus den Claims.
    pub fn identity(&self) -> Identity {
        Identity {
            sub: self.sub.clone(),
            name: self.name.clone(),
            roles: self.roles.clone(),
        }
    }
}

/// Dekodiert einen Access-Token ohne lokale Signaturpruefung.
///
/// Die Authentizitaet bestaetigt anschliessend die Introspektion beim IdP.
/// Der Header-Typ wird strikt geprueft, damit ein `id_token` nie als
/// Bearer-Token durchgeht (docs/SPECS.md §15, FR-02).
pub fn decode_access_token(token: &str, config: &AuthConfig) -> Result<AccessClaims, AuthError> {
    let payload = decode_jwt_payload(token)?;
    let header = decode_jwt_header(token)?;
    let typ = header.get("typ").and_then(Value::as_str).unwrap_or("");
    let application_type = format!("application/{ACCESS_TOKEN_HEADER_TYPE}");
    if typ != ACCESS_TOKEN_HEADER_TYPE && typ != application_type {
        return Err(AuthError::new(
            "Nur Access-Tokens mit typ 'at+jwt' werden akzeptiert; ein id_token ist als Bearer-Token nicht zulässig.",
        ));
    }

    let sub = payload
        .get("sub")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|sub| !sub.is_empty())
        .ok_or_else(|| AuthError::new("Der Token enthält keinen gültigen sub-Claim."))?
        .to_string();
    let issuer = payload
        .get("iss")
        .and_then(Value::as_str)
        .ok_or_else(|| AuthError::new("Der Token enthält keinen iss-Claim."))?
        .to_string();
    let expires_at = payload
        .get("exp")
        .and_then(Value::as_u64)
        .ok_or_else(|| AuthError::new("Der Token enthält keinen exp-Claim."))?;
    let audiences = parse_audiences(payload.get("aud"))?;
    let roles = parse_roles(payload.get(&config.roles_claim), &config.roles_claim)?;
    let name = payload
        .get(&config.name_claim)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(&sub)
        .to_string();

    Ok(AccessClaims {
        sub,
        name,
        roles,
        issuer,
        audiences,
        expires_at,
    })
}

/// Prueft Issuer, Ablauf und eigene Audience.
pub fn validate_claims(
    claims: &AccessClaims,
    config: &AuthConfig,
    now: u64,
) -> Result<(), AuthError> {
    if claims.issuer != config.issuer {
        return Err(AuthError::new(format!(
            "Der Token stammt von einem fremden Issuer: {}.",
            claims.issuer
        )));
    }
    if claims.expires_at <= now {
        return Err(AuthError::new("Der Token ist abgelaufen."));
    }
    if !claims
        .audiences
        .iter()
        .any(|audience| audience == &config.audience)
    {
        return Err(AuthError::new(
            "Der Token ist nicht für dieses Frontend ausgestellt.",
        ));
    }
    Ok(())
}

/// Prüft den per Token-Exchange erhaltenen Backend-Token.
///
/// Der Token muss zum selben Subjekt gehören und für die Backend-Audience
/// ausgestellt sein. Ein opaker Token (kein JWT) kann lokal nicht geprüft
/// werden; er wird unverändert an das Backend gegeben, das ihn autoritativ
/// prüft. Ein dekodierbarer Token wird dagegen strikt geprüft.
pub fn validate_backend_token(
    token: &str,
    expected_sub: &str,
    config: &AuthConfig,
) -> Result<(), AuthError> {
    if token.split('.').count() != 3 {
        return Ok(());
    }
    let claims = decode_access_token(token, config)?;
    if claims.sub != expected_sub {
        return Err(AuthError::new(
            "Der ausgetauschte Backend-Token gehört zu einem anderen Subjekt.",
        ));
    }
    if claims.issuer != config.issuer {
        return Err(AuthError::new(
            "Der ausgetauschte Backend-Token stammt von einem fremden Issuer.",
        ));
    }
    if !claims
        .audiences
        .iter()
        .any(|audience| audience == &config.backend_audience)
    {
        return Err(AuthError::new(
            "Der ausgetauschte Backend-Token ist nicht für das Backend ausgestellt.",
        ));
    }
    if claims.expires_at <= unix_now() {
        return Err(AuthError::new(
            "Der ausgetauschte Backend-Token ist abgelaufen.",
        ));
    }
    Ok(())
}

fn decode_jwt_header(token: &str) -> Result<Value, AuthError> {
    let part = token
        .split('.')
        .next()
        .ok_or_else(|| AuthError::new("Der Token ist kein JWT."))?;
    decode_json_part(part, "Header")
}

fn decode_jwt_payload(token: &str) -> Result<Value, AuthError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(AuthError::new("Der Token ist kein JWT mit drei Teilen."));
    }
    decode_json_part(parts[1], "Payload")
}

fn decode_json_part(part: &str, name: &str) -> Result<Value, AuthError> {
    let bytes = base64url_decode(part).map_err(|err| {
        AuthError::new(format!(
            "Der Token-{name} ist kein gültiges Base64url: {err}"
        ))
    })?;
    serde_json::from_slice(&bytes)
        .map_err(|err| AuthError::new(format!("Der Token-{name} ist kein gültiges JSON: {err}")))
}

fn parse_audiences(value: Option<&Value>) -> Result<Vec<String>, AuthError> {
    match value {
        Some(Value::String(text)) => Ok(vec![text.clone()]),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| AuthError::new("Der aud-Claim enthält einen Nicht-String."))
            })
            .collect(),
        Some(_) => Err(AuthError::new("Der aud-Claim hat ein unerwartetes Format.")),
        None => Err(AuthError::new("Der Token enthält keinen aud-Claim.")),
    }
}

fn parse_roles(value: Option<&Value>, claim: &str) -> Result<Vec<String>, AuthError> {
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str().map(str::to_string).ok_or_else(|| {
                    AuthError::new(format!(
                        "Der Rollen-Claim '{claim}' enthält einen Nicht-String."
                    ))
                })
            })
            .collect(),
        Some(Value::String(text)) => Ok(text.split_whitespace().map(str::to_string).collect()),
        Some(_) => Err(AuthError::new(format!(
            "Der Rollen-Claim '{claim}' hat ein unerwartetes Format."
        ))),
    }
}

// -------------------------------------------------------------------------
// OIDC-Port und HTTP-Adapter
// -------------------------------------------------------------------------

/// Tokens aus dem Code-Tausch oder Refresh.
#[derive(Clone, PartialEq, Eq)]
pub struct TokenSet {
    /// Access-Token.
    pub access_token: String,
    /// Refresh-Token, falls geliefert.
    pub refresh_token: Option<String>,
    /// ID-Token, falls geliefert.
    pub id_token: Option<String>,
    /// Gueltigkeitsdauer in Sekunden.
    pub expires_in: u64,
}

impl fmt::Debug for TokenSet {
    /// Redigiert alle Token; nur Feld-Präsenz und Lebensdauer werden gezeigt.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenSet")
            .field("access_token", &"<gesetzt>")
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "<gesetzt>"),
            )
            .field("id_token", &self.id_token.as_ref().map(|_| "<gesetzt>"))
            .field("expires_in", &self.expires_in)
            .finish()
    }
}

/// Antwort der Token-Introspektion (RFC 7662).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Introspection {
    /// `true`, wenn der Token aktiv ist.
    pub active: bool,
    /// Subjekt aus der Antwort, falls vorhanden.
    pub sub: Option<String>,
}

/// Port zum IdP: Code-Tausch, Refresh, Introspektion und Token-Exchange.
#[async_trait]
pub trait OidcClient: Send + Sync {
    /// Tauscht einen Autorisationscode gegen Tokens.
    async fn exchange_code(&self, code: &str, code_verifier: &str) -> Result<TokenSet, AuthError>;
    /// Erneuert Tokens mit einem Refresh-Token.
    async fn refresh(&self, refresh_token: &str) -> Result<TokenSet, AuthError>;
    /// Prueft einen Token beim IdP.
    async fn introspect(&self, token: &str) -> Result<Introspection, AuthError>;
    /// Tauscht einen User-Token gegen einen Backend-Token (`sub` bleibt).
    async fn exchange_for_backend(&self, subject_token: &str) -> Result<String, AuthError>;
    /// Holt einen Service-zu-Service-Token per `client_credentials`.
    async fn client_credentials(&self) -> Result<String, AuthError>;
}

/// HTTP-Adapter des IdP-Ports auf Basis von `reqwest`.
pub struct HttpOidcClient {
    client: reqwest::Client,
    config: Arc<AuthConfig>,
}

impl HttpOidcClient {
    /// Erzeugt den Adapter mit begrenztem Timeout.
    ///
    /// Ist `OIDC_CA_CERT_PATH` gesetzt, wird die CA-Root des internen IdP-
    /// HTTPS als zusaetzliche Vertrauenswurzel geladen; ein unlesbares oder
    /// ungueltiges Zertifikat ist ein Fehler, kein stiller Fallback.
    pub fn new(config: Arc<AuthConfig>) -> Result<Self, AuthError> {
        let mut builder = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(10));
        if let Some(path) = &config.ca_cert_path {
            let pem = std::fs::read(path).map_err(|err| {
                AuthError::new(format!(
                    "CA-Zertifikat '{path}' konnte nicht gelesen werden: {err}"
                ))
            })?;
            let certificate = reqwest::Certificate::from_pem(&pem).map_err(|err| {
                AuthError::new(format!(
                    "CA-Zertifikat '{path}' ist kein gültiges PEM: {err}"
                ))
            })?;
            builder = builder.add_root_certificate(certificate);
        }
        let client = builder.build().map_err(|err| {
            AuthError::new(format!("HTTP-Client konnte nicht erstellt werden: {err}"))
        })?;
        Ok(Self { client, config })
    }

    /// Sendet ein Formular an den Token-Endpunkt und liest die JSON-Antwort.
    async fn token_request(&self, body: String) -> Result<Value, AuthError> {
        self.post_json(&self.config.token_endpoint, body).await
    }

    async fn post_json(&self, url: &str, body: String) -> Result<Value, AuthError> {
        self.post_json_with_basic_auth(url, body, None).await
    }

    /// Wie [`Self::post_json`], optional mit HTTP-Basic-Authentifizierung
    /// (`client_secret_basic`, RFC 6749 Abschnitt 2.3.1).
    async fn post_json_with_basic_auth(
        &self,
        url: &str,
        body: String,
        basic_auth: Option<(&str, &str)>,
    ) -> Result<Value, AuthError> {
        let mut request = self
            .client
            .post(url)
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(body);
        if let Some((client_id, client_secret)) = basic_auth {
            request = request.basic_auth(client_id, Some(client_secret));
        }
        let response = request
            .send()
            .await
            .map_err(|err| AuthError::new(format!("IdP nicht erreichbar: {err}")))?;
        let status = response.status();
        let text = response.text().await.map_err(|err| {
            AuthError::new(format!("IdP-Antwort konnte nicht gelesen werden: {err}"))
        })?;
        if !status.is_success() {
            return Err(AuthError::new(format!(
                "IdP antwortet mit Status {status}: {}",
                truncate(&text, IDP_ERROR_TEXT_LIMIT)
            )));
        }
        serde_json::from_str(&text)
            .map_err(|err| AuthError::new(format!("IdP-Antwort ist kein gültiges JSON: {err}")))
    }

    fn client_auth(&self, body: &mut String) {
        body.push_str("&client_id=");
        body.push_str(&form_encode(&self.config.client_id));
        if let Some(secret) = &self.config.client_secret {
            body.push_str("&client_secret=");
            body.push_str(&form_encode(secret));
        }
    }

    /// Holt einen Token für den OTLP-Collector per `client_credentials`.
    ///
    /// Verwendet den Collector-Client und die Audience `otlp-collector`
    /// (ADR-002 Entscheidung 5/6).
    pub async fn collector_token(&self) -> Result<String, AuthError> {
        let client_id = self.config.collector_client_id.as_deref().ok_or_else(|| {
            AuthError::new("OIDC_COLLECTOR_CLIENT_ID fehlt für den Collector-Token.")
        })?;
        let mut body = form_body(&[
            ("grant_type", "client_credentials"),
            // Rauthy reads the RFC 8707 `resource` parameter for client_credentials
            // and ignores the non-standard `audience`.
            ("resource", &self.config.collector_audience),
        ]);
        body.push_str("&client_id=");
        body.push_str(&form_encode(client_id));
        if let Some(secret) = &self.config.collector_client_secret {
            body.push_str("&client_secret=");
            body.push_str(&form_encode(secret));
        }
        access_token(&self.token_request(body).await?)
    }
}

#[async_trait]
impl OidcClient for HttpOidcClient {
    async fn exchange_code(&self, code: &str, code_verifier: &str) -> Result<TokenSet, AuthError> {
        let mut body = form_body(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &self.config.redirect_uri),
            ("code_verifier", code_verifier),
            // RFC 8707: the code exchange must repeat the `resource` granted at
            // the authorization request, otherwise the access token carries no
            // `frontend` audience and validate_claims rejects it.
            ("resource", &self.config.audience),
        ]);
        self.client_auth(&mut body);
        token_set(&self.token_request(body).await?)
    }

    async fn refresh(&self, refresh_token: &str) -> Result<TokenSet, AuthError> {
        let mut body = form_body(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ]);
        self.client_auth(&mut body);
        token_set(&self.token_request(body).await?)
    }

    async fn introspect(&self, token: &str) -> Result<Introspection, AuthError> {
        let body = form_body(&[("token", token), ("token_type_hint", "access_token")]);
        // Rauthy authenticates introspection only via the Authorization header
        // (Basic or Bearer); client_id/client_secret in the body are ignored.
        let basic_auth = self
            .config
            .client_secret
            .as_deref()
            .map(|secret| (self.config.client_id.as_str(), secret));
        let value = self
            .post_json_with_basic_auth(&self.config.introspection_endpoint, body, basic_auth)
            .await?;
        let active = value
            .get("active")
            .and_then(Value::as_bool)
            .ok_or_else(|| {
                AuthError::new("Die Introspektions-Antwort enthält kein active-Feld.")
            })?;
        let sub = value
            .get("sub")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|sub| !sub.is_empty())
            .map(str::to_string);
        // Ein aktiver Token ohne sub ist keine brauchbare Antwort: die
        // Identität wäre nicht mehr an den Token gebunden (RFC 7662).
        if active && sub.is_none() {
            return Err(AuthError::new(
                "Die Introspektions-Antwort enthält keinen sub-Claim.",
            ));
        }
        Ok(Introspection { active, sub })
    }

    async fn exchange_for_backend(&self, subject_token: &str) -> Result<String, AuthError> {
        let mut body = form_body(&[
            ("grant_type", TOKEN_EXCHANGE_GRANT),
            ("subject_token", subject_token),
            ("subject_token_type", ACCESS_TOKEN_TYPE_URN),
            ("requested_token_type", ACCESS_TOKEN_TYPE_URN),
            // Rauthy accepts `audience` for the RFC 8693 exchange (it names the
            // exchange target), so the standard parameter stays here.
            ("audience", &self.config.backend_audience),
        ]);
        self.client_auth(&mut body);
        access_token(&self.token_request(body).await?)
    }

    async fn client_credentials(&self) -> Result<String, AuthError> {
        let mut body = form_body(&[
            ("grant_type", "client_credentials"),
            // Rauthy reads `resource` here; `audience` is ignored.
            ("resource", &self.config.backend_audience),
        ]);
        self.client_auth(&mut body);
        access_token(&self.token_request(body).await?)
    }
}

fn token_set(value: &Value) -> Result<TokenSet, AuthError> {
    Ok(TokenSet {
        access_token: access_token(value)?,
        refresh_token: value
            .get("refresh_token")
            .and_then(Value::as_str)
            .map(str::to_string),
        id_token: value
            .get("id_token")
            .and_then(Value::as_str)
            .map(str::to_string),
        expires_in: value
            .get("expires_in")
            .and_then(Value::as_u64)
            .unwrap_or(DEFAULT_EXPIRES_IN_SECS),
    })
}

fn access_token(value: &Value) -> Result<String, AuthError> {
    value
        .get("access_token")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(str::to_string)
        .ok_or_else(|| AuthError::new("Die IdP-Antwort enthält kein access_token."))
}

/// Formkodierung nach RFC 3986 (nur Unreserved bleiben).
pub fn form_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn form_body(params: &[(&str, &str)]) -> String {
    params
        .iter()
        .map(|(key, value)| format!("{}={}", form_encode(key), form_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn truncate(text: &str, limit: usize) -> &str {
    crate::truncate_utf8(text, limit)
}

// -------------------------------------------------------------------------
// Zustand, Middleware und Routen
// -------------------------------------------------------------------------

/// Geteilter Auth-Zustand des BFF.
#[derive(Clone)]
pub struct AuthState {
    /// Konfiguration.
    pub config: Arc<AuthConfig>,
    /// Sessions im Speicher.
    pub sessions: SessionStore,
    /// Offene Login-Vorgaenge.
    pub pending: PendingLogins,
    /// IdP-Port.
    pub oidc: Arc<dyn OidcClient>,
}

impl AuthState {
    /// Erzeugt den Auth-Zustand.
    pub fn new(config: AuthConfig, oidc: Arc<dyn OidcClient>) -> Self {
        Self {
            config: Arc::new(config),
            sessions: SessionStore::new(),
            pending: PendingLogins::new(),
            oidc,
        }
    }

    /// Refresht eine Session stumm, wenn sie kurz vor dem Ablauf steht.
    async fn refresh_if_needed(&self, id: &str, session: Session) -> Result<Session, AuthError> {
        let now = unix_now();
        if session.expires_at > now.saturating_add(self.config.refresh_skew_secs) {
            return Ok(session);
        }
        let Some(refresh_token) = session.refresh_token.clone() else {
            return Err(AuthError::new(
                "Die Sitzung ist abgelaufen; bitte erneut anmelden.",
            ));
        };
        let tokens = self.oidc.refresh(&refresh_token).await?;
        let mut updated = session;
        // Rollen veralten sonst: der erneuerte Token wird erneut geprüft und
        // seine Claims übernehmen die Session. Ein anderer sub ist ein
        // Sitzungsbruch und wird verworfen. Ein opaker (nicht dekodierbarer)
        // Token lässt die zuletzt geprüften Rollen unverändert; das wird
        // sichtbar gemeldet statt still verschluckt.
        match decode_access_token(&tokens.access_token, &self.config) {
            Ok(claims) => {
                if claims.sub != updated.sub {
                    return Err(AuthError::new(
                        "Die Sitzung ist ungültig: Der erneuerte Token gehört zu einem anderen Subjekt.",
                    ));
                }
                validate_claims(&claims, &self.config, now)?;
                updated.sub = claims.sub;
                updated.name = claims.name;
                updated.roles = claims.roles;
            }
            Err(err) => {
                eprintln!(
                    "Erneuerter Access-Token konnte nicht geprüft werden; Rollen bleiben unverändert: {err}"
                );
            }
        }
        updated.access_token = tokens.access_token;
        updated.expires_at = now.saturating_add(tokens.expires_in);
        if let Some(refresh_token) = tokens.refresh_token {
            updated.refresh_token = Some(refresh_token);
        }
        if let Some(id_token) = tokens.id_token {
            updated.id_token = Some(id_token);
        }
        self.sessions.update(id, updated.clone());
        Ok(updated)
    }
}

/// Middleware: verlangt eine gueltige Session.
///
/// Bei fehlender oder ungueltiger Identitaet antwortet sie mit `401` und
/// `WWW-Authenticate`. Die [`Authenticated`]-Identitaet liegt danach in den
/// Request-Extensions.
pub async fn require_session(
    State(auth): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Response {
    let Some(cookie) = session_cookie(request.headers()) else {
        return unauthorized("Es ist keine Sitzung vorhanden.");
    };
    let Some(session_id) = verify_session(&auth.config.session_secret, cookie) else {
        return unauthorized("Das Sitzungs-Cookie ist ungültig.");
    };
    let Some(session) = auth.sessions.get(&session_id) else {
        return unauthorized("Die Sitzung ist abgelaufen oder unbekannt.");
    };
    let session = match auth.refresh_if_needed(&session_id, session).await {
        Ok(session) => session,
        Err(err) => {
            auth.sessions.remove(&session_id);
            return unauthorized(&err.to_string());
        }
    };
    request.extensions_mut().insert(Authenticated {
        identity: Identity {
            sub: session.sub,
            name: session.name,
            roles: session.roles,
        },
        access_token: session.access_token,
    });
    next.run(request).await
}

/// `GET /auth/login`: leitet zur IdP-Login-Seite (Code + PKCE).
pub async fn login_handler(Extension(auth): Extension<AuthState>) -> Response {
    let state = random_token();
    let nonce = random_token();
    let verifier = code_verifier();
    let now = unix_now();
    auth.pending.insert(
        state.clone(),
        PendingLogin {
            code_verifier: verifier.clone(),
            nonce: nonce.clone(),
            created_at: now,
        },
        now,
    );
    let url = authorization_url(&auth.config, &state, &nonce, &code_challenge(&verifier));
    let mut response = Redirect::to(&url).into_response();
    // Bindet den state an diesen Browser: der Callback verlangt dieses
    // Cookie. Kurzlebig wie der PendingLogin-Eintrag.
    response.headers_mut().insert(
        header::SET_COOKIE,
        login_state_set_cookie(&state, PENDING_LOGIN_TTL_SECS, auth.config.cookie_secure),
    );
    response
}

/// Generische Meldung fuer einen fehlenden, fremden oder abgelaufenen `state`.
const STATE_INVALID: &str = "Der state-Parameter ist ungültig oder abgelaufen.";

/// `GET /auth/callback` (auch `/login/oauth2/code/rauthy`): Code-Tausch,
/// Token-Pruefung und Session-Anlage.
///
/// Das `state`-Cookie wird auf jedem Pfad geloescht (einmalig verwendbar).
pub async fn callback_handler(
    Extension(auth): Extension<AuthState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let cookie_secure = auth.config.cookie_secure;
    let mut response = callback_response(auth, &headers, params).await;
    response
        .headers_mut()
        .append(header::SET_COOKIE, login_state_clear_cookie(cookie_secure));
    response
}

async fn callback_response(
    auth: AuthState,
    headers: &HeaderMap,
    params: HashMap<String, String>,
) -> Response {
    if let Some(error) = params.get("error") {
        let description = params
            .get("error_description")
            .map(|value| format!(" ({value})"))
            .unwrap_or_default();
        return detail(
            StatusCode::BAD_REQUEST,
            &format!("Die Anmeldung am IdP ist fehlgeschlagen: {error}{description}"),
        );
    }
    let Some(code) = params.get("code") else {
        return detail(
            StatusCode::BAD_REQUEST,
            "Der Callback enthält keinen code-Parameter.",
        );
    };
    let Some(state) = params.get("state") else {
        return detail(
            StatusCode::BAD_REQUEST,
            "Der Callback enthält keinen state-Parameter.",
        );
    };
    // RFC 9700: der state muss zum initiierenden Browser gehoeren, sonst
    // koennte ein Angreifer einen fremden Login unterschieben. Ein
    // Konstantzeitvergleich ist hier nicht noetig: state ist ein
    // oeffentlicher Zufallswert in der URL und kein Geheimnis.
    let Some(cookie_state) = login_state_cookie(headers) else {
        return detail(StatusCode::BAD_REQUEST, STATE_INVALID);
    };
    if cookie_state != state.as_str() {
        return detail(StatusCode::BAD_REQUEST, STATE_INVALID);
    }
    let Some(pending) = auth.pending.take(state) else {
        return detail(StatusCode::BAD_REQUEST, STATE_INVALID);
    };

    let tokens = match auth.oidc.exchange_code(code, &pending.code_verifier).await {
        Ok(tokens) => tokens,
        Err(err) => {
            return detail(
                StatusCode::BAD_GATEWAY,
                &format!("Der Code-Tausch mit dem IdP ist fehlgeschlagen: {err}"),
            );
        }
    };

    let claims = match decode_access_token(&tokens.access_token, &auth.config) {
        Ok(claims) => claims,
        Err(err) => return unauthorized(&err.to_string()),
    };
    if let Err(err) = validate_claims(&claims, &auth.config, unix_now()) {
        return unauthorized(&err.to_string());
    }

    let introspection = match auth.oidc.introspect(&tokens.access_token).await {
        Ok(introspection) => introspection,
        Err(err) => {
            return detail(
                StatusCode::BAD_GATEWAY,
                &format!("Die Token-Introspektion ist fehlgeschlagen: {err}"),
            );
        }
    };
    if !introspection.active {
        return unauthorized("Der Access-Token ist beim IdP nicht aktiv.");
    }
    if let Some(sub) = introspection.sub {
        if sub != claims.sub {
            return unauthorized("Die Introspektion meldet einen anderen sub als der Token.");
        }
    }

    if let Some(id_token) = &tokens.id_token {
        match nonce_of(id_token) {
            Ok(Some(nonce)) if nonce == pending.nonce => {}
            Ok(_) => return unauthorized("Die Nonce des ID-Tokens ist ungültig."),
            Err(err) => return unauthorized(&err.to_string()),
        }
    } else {
        return unauthorized("Der IdP hat kein ID-Token geliefert; die Nonce ist nicht prüfbar.");
    }

    let session = Session {
        sub: claims.sub,
        name: claims.name,
        roles: claims.roles,
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        id_token: tokens.id_token,
        expires_at: unix_now().saturating_add(tokens.expires_in),
    };
    let session_id = auth.sessions.insert(session);
    let signed = sign_session(&auth.config.session_secret, &session_id);

    let mut response = Redirect::to("/").into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        session_set_cookie(
            &signed,
            auth.config.session_ttl_secs,
            auth.config.cookie_secure,
        ),
    );
    response
}

/// `GET /auth/logout`: loescht die Session und leitet zum RP-initiierten
/// Logout an den IdP.
pub async fn logout_handler(Extension(auth): Extension<AuthState>, headers: HeaderMap) -> Response {
    let mut id_token_hint = None;
    if let Some(cookie) = session_cookie(&headers) {
        if let Some(session_id) = verify_session(&auth.config.session_secret, cookie) {
            if let Some(session) = auth.sessions.remove(&session_id) {
                id_token_hint = session.id_token;
            }
        }
    }
    let location = end_session_url(&auth.config, id_token_hint.as_deref());
    let mut response = Redirect::to(&location).into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        session_clear_cookie(auth.config.cookie_secure),
    );
    response
}

/// Baut die Autorisations-URL mit `state`, `nonce` und PKCE-Challenge.
pub fn authorization_url(config: &AuthConfig, state: &str, nonce: &str, challenge: &str) -> String {
    format!(
        "{}?response_type=code&client_id={}&redirect_uri={}&scope={}&resource={}&state={}&nonce={}&code_challenge={}&code_challenge_method=S256",
        config.authorization_endpoint,
        form_encode(&config.client_id),
        form_encode(&config.redirect_uri),
        form_encode(&config.scopes),
        // RFC 8707: bind the authorization code to the WebUI audience so the
        // code exchange can request the same `resource`.
        form_encode(&config.audience),
        form_encode(state),
        form_encode(nonce),
        form_encode(challenge),
    )
}

/// Baut die Logout-URL des IdP (RP-initiiert).
pub fn end_session_url(config: &AuthConfig, id_token_hint: Option<&str>) -> String {
    let mut url = format!(
        "{}?client_id={}&post_logout_redirect_uri={}",
        config.end_session_endpoint,
        form_encode(&config.client_id),
        form_encode(&config.post_logout_redirect_uri),
    );
    if let Some(hint) = id_token_hint {
        url.push_str("&id_token_hint=");
        url.push_str(&form_encode(hint));
    }
    url
}

fn nonce_of(id_token: &str) -> Result<Option<String>, AuthError> {
    let payload = decode_jwt_payload(id_token)?;
    Ok(payload
        .get("nonce")
        .and_then(Value::as_str)
        .map(str::to_string))
}

/// Baut die `401`-Antwort mit Challenge und JSON-Fehlerform.
pub(crate) fn unauthorized(message: &str) -> Response {
    let mut response = detail(StatusCode::UNAUTHORIZED, message);
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_static("Bearer realm=\"calculator-frontend\""),
    );
    response
}

/// Baut eine JSON-Fehlerantwort `{"detail":"…"}`.
pub(crate) fn detail(status: StatusCode, detail: &str) -> Response {
    let body = json!({ "detail": detail }).to_string();
    let mut response = (status, body).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> AuthConfig {
        let mut map = HashMap::new();
        map.insert(
            "OIDC_ISSUER".to_string(),
            "https://idp.example/auth/v1/".to_string(),
        );
        map.insert("OIDC_CLIENT_ID_BFF".to_string(), "bff".to_string());
        map.insert(
            "OIDC_REDIRECT_URI".to_string(),
            "https://localhost:8443/login/oauth2/code/rauthy".to_string(),
        );
        map.insert(
            "OIDC_POST_LOGOUT_REDIRECT_URI".to_string(),
            "https://localhost:8443/".to_string(),
        );
        map.insert(
            "SESSION_SECRET".to_string(),
            "0123456789abcdef0123456789abcdef".to_string(), // devskim: ignore DS173237 (Testdummy, kein Geheimnis)
        );
        AuthConfig::from_map(&map).unwrap()
    }

    fn token_with(header: Value, payload: Value) -> String {
        format!(
            "{}.{}.signatur",
            crate::session::base64url_encode(header.to_string().as_bytes()),
            crate::session::base64url_encode(payload.to_string().as_bytes()),
        )
    }

    #[test]
    fn config_requires_issuer_client_and_secret() {
        let empty = HashMap::new();
        assert!(AuthConfig::from_map(&empty).is_err());

        let mut short_secret = HashMap::new();
        short_secret.insert(
            "OIDC_ISSUER".to_string(),
            "https://idp.example/auth/v1/".to_string(),
        );
        short_secret.insert("OIDC_CLIENT_ID_BFF".to_string(), "bff".to_string());
        short_secret.insert("SESSION_SECRET".to_string(), "kurz".to_string());
        assert!(AuthConfig::from_map(&short_secret).is_err());

        let config = config();
        assert_eq!(config.issuer, "https://idp.example/auth/v1/");
        assert!(config
            .authorization_endpoint
            .starts_with("https://idp.example/auth/v1/"));
        assert!(config.cookie_secure);
    }

    #[test]
    fn config_does_not_print_the_secret() {
        let text = format!("{:?}", config());
        assert!(!text.contains("0123456789abcdef"));
        assert!(text.contains("<gesetzt>"));
    }

    #[test]
    fn unreadable_ca_certificate_is_an_error() {
        let mut map = HashMap::new();
        map.insert(
            "OIDC_ISSUER".to_string(),
            "https://idp.example/auth/v1/".to_string(),
        );
        map.insert("OIDC_CLIENT_ID_BFF".to_string(), "bff".to_string());
        map.insert(
            "OIDC_REDIRECT_URI".to_string(),
            "https://localhost:8443/login/oauth2/code/rauthy".to_string(),
        );
        map.insert(
            "OIDC_POST_LOGOUT_REDIRECT_URI".to_string(),
            "https://localhost:8443/".to_string(),
        );
        map.insert(
            "SESSION_SECRET".to_string(),
            "0123456789abcdef0123456789abcdef".to_string(), // devskim: ignore DS173237 (Testdummy, kein Geheimnis)
        );
        map.insert(
            "OIDC_CA_CERT_PATH".to_string(),
            "/gibt/es/nicht/ca.pem".to_string(),
        );
        let config = AuthConfig::from_map(&map).unwrap();
        assert_eq!(
            config.ca_cert_path.as_deref(),
            Some("/gibt/es/nicht/ca.pem")
        );
        assert!(HttpOidcClient::new(Arc::new(config)).is_err());
    }

    #[test]
    fn access_token_claims_are_parsed() {
        let token = token_with(
            json!({ "typ": "at+jwt", "alg": "RS256" }),
            json!({
                "sub": "user-1",
                "iss": "https://idp.example/auth/v1/",
                "aud": ["frontend", "backend"],
                "exp": 2000,
                "roles": ["admin", "user"],
                "preferred_username": "User Eins"
            }),
        );
        let claims = decode_access_token(&token, &config()).unwrap();
        assert_eq!(claims.sub, "user-1");
        assert_eq!(claims.name, "User Eins");
        assert_eq!(claims.roles, vec!["admin", "user"]);
        assert_eq!(claims.audiences, vec!["frontend", "backend"]);
        assert!(validate_claims(&claims, &config(), 1000).is_ok());
        assert!(claims.identity().is_admin());
    }

    #[test]
    fn id_token_is_rejected_as_bearer_token() {
        let token = token_with(
            json!({ "typ": "JWT" }),
            json!({ "sub": "user-1", "iss": "https://idp.example/auth/v1/", "aud": "frontend", "exp": 2000 }),
        );
        let err = decode_access_token(&token, &config()).unwrap_err();
        assert!(err.to_string().contains("id_token"), "{err}");
    }

    #[test]
    fn wrong_issuer_expired_and_foreign_audience_are_rejected() {
        let base = AccessClaims {
            sub: "user-1".to_string(),
            name: "User Eins".to_string(),
            roles: vec!["user".to_string()],
            issuer: "https://idp.example/auth/v1/".to_string(),
            audiences: vec!["frontend".to_string()],
            expires_at: 2000,
        };
        assert!(validate_claims(&base, &config(), 1000).is_ok());

        let mut wrong_issuer = base.clone();
        wrong_issuer.issuer = "https://fremd.example/".to_string();
        assert!(validate_claims(&wrong_issuer, &config(), 1000).is_err());

        let mut expired = base.clone();
        expired.expires_at = 1000;
        assert!(validate_claims(&expired, &config(), 1000).is_err());

        let mut foreign = base;
        foreign.audiences = vec!["backend".to_string()];
        assert!(validate_claims(&foreign, &config(), 1000).is_err());
    }

    #[test]
    fn form_encoding_escapes_reserved_characters() {
        assert_eq!(form_encode("a b&c/d"), "a%20b%26c%2Fd");
        assert_eq!(form_encode("unreserved-._~"), "unreserved-._~");
        assert_eq!(form_body(&[("a", "1 2"), ("b", "x&y")]), "a=1%202&b=x%26y");
    }

    #[test]
    fn authorization_and_logout_urls_carry_parameters() {
        let config = config();
        // Echte Zufallswerte statt Literale: keine hartkodierte Nonce/Challenge.
        let state = random_token();
        let nonce = random_token();
        let challenge = random_token();
        let url = authorization_url(&config, &state, &nonce, &challenge);
        assert!(url.contains("response_type=code"));
        assert!(url.contains(&format!("state={state}")));
        assert!(url.contains(&format!("nonce={nonce}")));
        assert!(url.contains(&format!("code_challenge={challenge}")));
        assert!(url.contains("code_challenge_method=S256"));

        let logout = end_session_url(&config, Some("id-token"));
        assert!(logout.contains("id_token_hint=id-token"));
        assert!(logout.contains("post_logout_redirect_uri="));
    }

    fn backend_token(sub: &str, aud: &str) -> String {
        token_with(
            json!({ "typ": "at+jwt", "alg": "RS256" }),
            json!({
                "sub": sub,
                "iss": "https://idp.example/auth/v1/",
                "aud": aud,
                "exp": unix_now() + 3600,
            }),
        )
    }

    #[test]
    fn exchanged_backend_token_is_checked_for_subject_and_audience() {
        let config = config();
        let token = backend_token("user-1", "backend");
        assert!(validate_backend_token(&token, "user-1", &config).is_ok());
        assert!(validate_backend_token(&token, "user-2", &config).is_err());
        let wrong_audience = backend_token("user-1", "frontend");
        assert!(validate_backend_token(&wrong_audience, "user-1", &config).is_err());
    }

    #[test]
    fn token_set_debug_redacts_tokens() {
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
                "Debug-Ausgabe darf Tokens nicht im Klartext zeigen"
            );
        }
    }

    struct FakeOidc {
        refreshed: std::sync::Mutex<Vec<String>>,
    }

    #[async_trait]
    impl OidcClient for FakeOidc {
        async fn exchange_code(&self, _code: &str, _verifier: &str) -> Result<TokenSet, AuthError> {
            Err(AuthError::new("nicht verwendet"))
        }

        async fn refresh(&self, refresh_token: &str) -> Result<TokenSet, AuthError> {
            self.refreshed
                .lock()
                .unwrap()
                .push(refresh_token.to_string());
            Ok(TokenSet {
                access_token: "neu".to_string(),
                refresh_token: Some("refresh-2".to_string()),
                id_token: None,
                expires_in: 300,
            })
        }

        async fn introspect(&self, _token: &str) -> Result<Introspection, AuthError> {
            Err(AuthError::new("nicht verwendet"))
        }

        async fn exchange_for_backend(&self, _subject_token: &str) -> Result<String, AuthError> {
            Err(AuthError::new("nicht verwendet"))
        }

        async fn client_credentials(&self) -> Result<String, AuthError> {
            Err(AuthError::new("nicht verwendet"))
        }
    }

    fn session(expires_at: u64, refresh_token: Option<&str>) -> Session {
        Session {
            sub: "user-1".to_string(),
            name: "User Eins".to_string(),
            roles: vec!["user".to_string()],
            access_token: "alt".to_string(),
            refresh_token: refresh_token.map(str::to_string),
            id_token: None,
            expires_at,
        }
    }

    #[tokio::test]
    async fn expired_session_is_refreshed_silently() {
        let oidc = Arc::new(FakeOidc {
            refreshed: std::sync::Mutex::new(Vec::new()),
        });
        let state = AuthState::new(config(), oidc.clone());
        let id = state.sessions.insert(session(0, Some("refresh-1")));
        let current = state.sessions.get(&id).unwrap();

        let refreshed = state.refresh_if_needed(&id, current).await.unwrap();

        assert_eq!(refreshed.access_token, "neu");
        assert_eq!(refreshed.refresh_token.as_deref(), Some("refresh-2"));
        assert_eq!(state.sessions.get(&id).unwrap().access_token, "neu");
        assert_eq!(
            oidc.refreshed.lock().unwrap().as_slice(),
            ["refresh-1".to_string()]
        );
    }

    #[tokio::test]
    async fn expired_session_without_refresh_token_fails() {
        let oidc = Arc::new(FakeOidc {
            refreshed: std::sync::Mutex::new(Vec::new()),
        });
        let state = AuthState::new(config(), oidc);
        let id = state.sessions.insert(session(0, None));
        let current = state.sessions.get(&id).unwrap();

        assert!(state.refresh_if_needed(&id, current).await.is_err());
    }

    #[tokio::test]
    async fn valid_session_is_not_refreshed() {
        let oidc = Arc::new(FakeOidc {
            refreshed: std::sync::Mutex::new(Vec::new()),
        });
        let state = AuthState::new(config(), oidc.clone());
        let id = state
            .sessions
            .insert(session(unix_now() + 3600, Some("refresh-1")));
        let current = state.sessions.get(&id).unwrap();

        let unchanged = state.refresh_if_needed(&id, current).await.unwrap();

        assert_eq!(unchanged.access_token, "alt");
        assert!(oidc.refreshed.lock().unwrap().is_empty());
    }

    fn auth_state() -> AuthState {
        AuthState::new(
            config(),
            Arc::new(FakeOidc {
                refreshed: std::sync::Mutex::new(Vec::new()),
            }),
        )
    }

    fn pending(state: &AuthState, value: &str) {
        state.pending.insert(
            value.to_string(),
            PendingLogin {
                code_verifier: "verifier".to_string(),
                nonce: "nonce".to_string(),
                created_at: unix_now(),
            },
            unix_now(),
        );
    }

    fn query(pairs: &[(&str, &str)]) -> Query<HashMap<String, String>> {
        Query(
            pairs
                .iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
        )
    }

    fn set_cookie(response: &Response) -> &str {
        response
            .headers()
            .get(header::SET_COOKIE)
            .expect("Set-Cookie fehlt")
            .to_str()
            .unwrap()
    }

    #[tokio::test]
    async fn login_sets_state_cookie_bound_to_redirect() {
        let response = login_handler(Extension(auth_state())).await;

        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let cookie = set_cookie(&response);
        assert!(cookie.starts_with("calc_login_state="), "{cookie}");
        assert!(cookie.contains("Path=/"), "{cookie}");
        assert!(cookie.contains("HttpOnly"), "{cookie}");
        assert!(cookie.contains("SameSite=Lax"), "{cookie}");
        assert!(cookie.contains("Secure"), "{cookie}");
        assert!(
            cookie.contains(&format!("Max-Age={PENDING_LOGIN_TTL_SECS}")),
            "{cookie}"
        );
        let value = cookie
            .split(';')
            .next()
            .unwrap()
            .strip_prefix("calc_login_state=")
            .unwrap();
        let location = response
            .headers()
            .get(header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(location.contains(&format!("state={value}")), "{location}");
    }

    #[tokio::test]
    async fn callback_without_state_cookie_is_rejected_without_consuming_pending() {
        let state = auth_state();
        pending(&state, "state-1");

        let response = callback_handler(
            Extension(state.clone()),
            HeaderMap::new(),
            query(&[("code", "code-1"), ("state", "state-1")]),
        )
        .await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(state.pending.len(), 1);
        let cookie = set_cookie(&response);
        assert!(cookie.starts_with("calc_login_state=;"), "{cookie}");
        assert!(cookie.contains("Max-Age=0"), "{cookie}");
    }

    #[tokio::test]
    async fn callback_with_foreign_state_cookie_is_rejected_without_consuming_pending() {
        let state = auth_state();
        pending(&state, "state-1");
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("calc_login_state=state-2"),
        );

        let response = callback_handler(
            Extension(state.clone()),
            headers,
            query(&[("code", "code-1"), ("state", "state-1")]),
        )
        .await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(state.pending.len(), 1);
        assert!(set_cookie(&response).contains("Max-Age=0"));
    }

    #[tokio::test]
    async fn callback_with_matching_state_cookie_consumes_pending() {
        let state = auth_state();
        pending(&state, "state-1");
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("calc_session=abc.def; calc_login_state=state-1"),
        );

        let response = callback_handler(
            Extension(state.clone()),
            headers,
            query(&[("code", "code-1"), ("state", "state-1")]),
        )
        .await;

        // Der Code-Tausch scheitert am Fake-IdP; entscheidend ist, dass der
        // PendingLogin nach dem erfolgreichen state-Vergleich verbraucht wurde.
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
        assert_eq!(state.pending.len(), 0);
    }
}
