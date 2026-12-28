//! Token-Validierung des Backends (`calc_backend::auth`).
//!
//! Jede empfangende Komponente prüft Access-Tokens selbst
//! (docs/SPECS.md §15, FR-02): Signatur über das Rauthy-JWKS, `iss`, `exp`,
//! die eigene Audience `backend` und den Typ `at+jwt`. Ein `id_token` wird
//! nie als Bearer-Token akzeptiert. Die Identität aus dem Token trägt den
//! autoritativen `sub`; das Backend übernimmt keinen vom Client
//! übermittelten Eigentümer.
//!
//! Das JWKS wird mit einem Cache gehalten, beim Start im Hintergrund
//! vorgeladen (Prefetch) und bei TTL-Ablauf stale-while-revalidate bedient;
//! bei einem unbekannten `kid` wird höchstens einmal je Mindestintervall neu
//! geladen. Fehlt eine gültige Identität, antwortet die Middleware mit `401`
//! und einer `WWW-Authenticate`-Challenge (docs/design-auth.md §11).

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use jsonwebtoken::jwk::{AlgorithmParameters, JwkSet};
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde_json::{Map, Value};
use tokio::sync::{Mutex, RwLock};

use crate::ports::Owner;

/// Header-Typ eines OIDC-Access-Tokens (RFC 9068).
const ACCESS_TOKEN_TYPE: &str = "at+jwt";
/// Vorgabe für den Rollen-Claim im Access-Token.
pub const DEFAULT_ROLES_CLAIM: &str = "roles";
/// Vorgabe für den Anzeigenamen im Access-Token.
pub const DEFAULT_NAME_CLAIM: &str = "preferred_username";
/// Vorgabe für die Gültigkeitsdauer des JWKS-Caches in Sekunden.
pub const DEFAULT_JWKS_TTL_SECS: u64 = 300;
/// Mindestabstand zwischen zwei JWKS-Neuladungen bei unbekanntem `kid`.
const MIN_REFRESH_INTERVAL: Duration = Duration::from_secs(10);
/// Connect-/Read-Timeout des JWKS-HTTP-Clients.
const JWKS_HTTP_TIMEOUT: Duration = Duration::from_secs(5);

/// Konfiguration der Token-Validierung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthConfig {
    /// Erwarteter Issuer, zum Beispiel `https://localhost:8140/auth/v1/`.
    pub issuer: String,
    /// JWKS-Endpunkt des IdP.
    pub jwks_url: String,
    /// Erwartete Audience; im Backend `backend`.
    pub audience: String,
    /// Claim-Name der Rollen.
    pub roles_claim: String,
    /// Claim-Name des Anzeigenamens.
    pub name_claim: String,
    /// Toleranz für `exp` in Sekunden.
    pub leeway_secs: u64,
    /// Gültigkeitsdauer des JWKS-Caches.
    pub jwks_ttl: Duration,
}

impl AuthConfig {
    /// Baut eine Konfiguration aus Issuer, JWKS-URL und Audience.
    pub fn new(
        issuer: impl Into<String>,
        jwks_url: impl Into<String>,
        audience: impl Into<String>,
    ) -> Self {
        Self {
            issuer: issuer.into(),
            jwks_url: jwks_url.into(),
            audience: audience.into(),
            roles_claim: DEFAULT_ROLES_CLAIM.to_string(),
            name_claim: DEFAULT_NAME_CLAIM.to_string(),
            leeway_secs: 5,
            jwks_ttl: Duration::from_secs(DEFAULT_JWKS_TTL_SECS),
        }
    }
}

/// Fehler bei der Token-Prüfung oder beim Laden des JWKS.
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

/// Geprüfte Identität eines Aufrufers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// Autoritativer Subjekt-Claim; daraus wird der Eigentümer.
    pub sub: String,
    /// Anzeigename aus dem Token, sonst `sub`.
    pub name: String,
    /// Rollen aus dem Token (`admin`, `user`, …).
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

    /// Eigentümer-Kontext für die Persistenz.
    pub fn owner(&self) -> Owner {
        Owner {
            sub: self.sub.clone(),
            name: self.name.clone(),
            is_admin: self.is_admin(),
        }
    }

    /// Baut die Identität aus den rohen Claims.
    fn from_claims(claims: &Map<String, Value>, config: &AuthConfig) -> Result<Self, AuthError> {
        let sub = claims
            .get("sub")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|sub| !sub.is_empty())
            .ok_or_else(|| AuthError::new("Der Token enthält keinen gültigen sub-Claim."))?
            .to_string();
        let name = claims
            .get(&config.name_claim)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or(&sub)
            .to_string();
        let roles = parse_roles(claims.get(&config.roles_claim), &config.roles_claim)?;
        Ok(Self { sub, name, roles })
    }
}

/// Liest Rollen aus einem Array oder einem leerzeichengetrennten String.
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
        Some(Value::String(text)) => Ok(text
            .split_whitespace()
            .map(str::to_string)
            .collect::<Vec<String>>()),
        Some(_) => Err(AuthError::new(format!(
            "Der Rollen-Claim '{claim}' hat ein unerwartetes Format."
        ))),
    }
}

/// JWKS-Cache mit begrenzter Neuladung.
struct JwksCache {
    client: reqwest::Client,
    url: String,
    ttl: Duration,
    cached: RwLock<Option<CachedJwks>>,
    refresh: Mutex<()>,
    /// `true`, solange ein entkoppelter JWKS-Abruf läuft (Single-Flight).
    refreshing: AtomicBool,
}

struct CachedJwks {
    set: JwkSet,
    fetched_at: Instant,
}

impl JwksCache {
    fn new(
        url: impl Into<String>,
        ttl: Duration,
        ca_cert_path: Option<&str>,
    ) -> Result<Self, AuthError> {
        let mut builder = reqwest::Client::builder()
            .connect_timeout(JWKS_HTTP_TIMEOUT)
            .timeout(JWKS_HTTP_TIMEOUT);
        if let Some(path) = ca_cert_path {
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
        Ok(Self {
            client,
            url: url.into(),
            ttl,
            cached: RwLock::new(None),
            refresh: Mutex::new(()),
            refreshing: AtomicBool::new(false),
        })
    }

    /// Liefert den Verifikationsschlüssel zu einem `kid`.
    ///
    /// Ein vorhandener Schlüssel wird auch nach Ablauf der TTL sofort bedient
    /// (Stale-while-revalidate); der Refresh läuft entkoppelt im Hintergrund.
    /// Der eigentliche JWKS-Abruf ist vom Aufrufer-Future entkoppelt: Bricht
    /// die Deadline den Aufruf ab, läuft der Abruf weiter und füllt den Cache.
    async fn key_for(self: &Arc<Self>, kid: &str) -> Result<DecodingKey, AuthError> {
        if let Some(cached) = self.cached.read().await.as_ref() {
            let age = cached.fetched_at.elapsed();
            if let Some(key) = decoding_key(&cached.set, kid)? {
                if age >= self.ttl {
                    self.spawn_refresh();
                }
                return Ok(key);
            }
            if age < MIN_REFRESH_INTERVAL {
                return Err(unknown_kid(kid));
            }
        }

        self.populate().await?;
        let cached = self.cached.read().await;
        let cached = cached
            .as_ref()
            .ok_or_else(|| AuthError::new("Das JWKS konnte nicht geladen werden."))?;
        decoding_key(&cached.set, kid)?.ok_or_else(|| unknown_kid(kid))
    }

    /// Lädt das JWKS serialisiert und vom Aufrufer entkoppelt: Der HTTP-Abruf
    /// läuft in einem eigenen Task, damit ein Abbruch des Aufrufer-Futures ihn
    /// nicht abbricht und den Cache nicht kalt zurücklässt. Die
    /// Double-Check-Prüfung verhindert einen redundanten Abruf direkt nach
    /// einem parallelen erfolgreichen Abruf.
    async fn populate(self: &Arc<Self>) -> Result<(), AuthError> {
        let _guard = self.refresh.lock().await;
        if let Some(cached) = self.cached.read().await.as_ref() {
            if cached.fetched_at.elapsed() < MIN_REFRESH_INTERVAL {
                return Ok(());
            }
        }
        // Single-Flight: Läuft bereits ein entkoppelter Abruf (der vorherige
        // Aufrufer hat den Mutex bei Deadline-Abbruch freigegeben, sein Abruf
        // läuft aber weiter), warten wir auf dessen Abschluss statt einen
        // zweiten Abruf zu starten.
        if self.refreshing.load(Ordering::Acquire) {
            drop(_guard);
            self.wait_until_idle().await;
            return Ok(());
        }

        self.refreshing.store(true, Ordering::Release);
        let cache = Arc::clone(self);
        let task = tokio::spawn(async move {
            match cache.fetch().await {
                Ok(set) => {
                    *cache.cached.write().await = Some(CachedJwks {
                        set,
                        fetched_at: Instant::now(),
                    });
                    cache.refreshing.store(false, Ordering::Release);
                    Ok(())
                }
                Err(err) => {
                    // Klare Reset-Logik auch im Fehlerfall.
                    cache.refreshing.store(false, Ordering::Release);
                    Err(err)
                }
            }
        });
        match task.await {
            Ok(result) => result,
            Err(join_err) => {
                self.refreshing.store(false, Ordering::Release);
                Err(AuthError::new(format!(
                    "JWKS-Abruf ist abgebrochen: {join_err}"
                )))
            }
        }
    }

    /// Wartet, bis der laufende entkoppelte Abruf beendet ist (Erfolg oder
    /// Fehler). Hält keine Locks; die kurze Poll-Periode betrifft nur das
    /// seltene Zeitfenster eines in-flight-Abrufs.
    async fn wait_until_idle(&self) {
        loop {
            if !self.refreshing.load(Ordering::Acquire) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// Stößt einen entkoppelten JWKS-Abruf im Hintergrund an (Prefetch beim
    /// Start und Stale-while-revalidate). Fehler sind sichtbar, nicht stumm.
    fn spawn_refresh(self: &Arc<Self>) {
        let cache = Arc::clone(self);
        tokio::spawn(async move {
            if let Err(err) = cache.populate().await {
                eprintln!("JWKS-Abruf im Hintergrund fehlgeschlagen: {err}");
            }
        });
    }

    async fn fetch(&self) -> Result<JwkSet, AuthError> {
        let response =
            self.client.get(&self.url).send().await.map_err(|err| {
                AuthError::new(format!("JWKS konnte nicht geladen werden: {err}"))
            })?;
        if !response.status().is_success() {
            return Err(AuthError::new(format!(
                "JWKS-Endpunkt antwortet mit Status {}.",
                response.status()
            )));
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|err| AuthError::new(format!("JWKS konnte nicht gelesen werden: {err}")))?;
        serde_json::from_slice::<JwkSet>(&bytes)
            .map_err(|err| AuthError::new(format!("JWKS ist kein gültiges JWK-Set: {err}")))
    }
}

fn unknown_kid(kid: &str) -> AuthError {
    AuthError::new(format!("Kein JWKS-Schlüssel für kid '{kid}' gefunden."))
}

/// Baut aus einem JWK den Verifikationsschlüssel.
///
/// Symmetrische Schlüssel (`oct`) werden abgelehnt, damit ein öffentlicher
/// JWKS-Schlüssel nie als HMAC-Geheimnis missbraucht werden kann.
fn decoding_key(set: &JwkSet, kid: &str) -> Result<Option<DecodingKey>, AuthError> {
    let Some(jwk) = set.find(kid) else {
        return Ok(None);
    };
    match &jwk.algorithm {
        AlgorithmParameters::RSA(_)
        | AlgorithmParameters::EllipticCurve(_)
        | AlgorithmParameters::OctetKeyPair(_) => {}
        AlgorithmParameters::OctetKey(_) => {
            return Err(AuthError::new(format!(
                "JWKS-Schlüssel '{kid}' ist ein symmetrischer Schlüssel und wird abgelehnt."
            )));
        }
        _ => {
            return Err(AuthError::new(format!(
                "JWKS-Schlüssel '{kid}' hat einen nicht unterstützten Typ."
            )));
        }
    }
    DecodingKey::from_jwk(jwk)
        .map(Some)
        .map_err(|err| AuthError::new(format!("JWKS-Schlüssel '{kid}' ist ungültig: {err}")))
}

/// Quelle der Verifikationsschlüssel.
enum KeySource {
    Remote(Arc<JwksCache>),
    Static(JwkSet),
}

impl KeySource {
    async fn key_for(&self, kid: &str) -> Result<DecodingKey, AuthError> {
        match self {
            KeySource::Remote(cache) => cache.key_for(kid).await,
            KeySource::Static(set) => decoding_key(set, kid)?.ok_or_else(|| unknown_kid(kid)),
        }
    }
}

/// Prüfer für Bearer-Access-Tokens.
pub struct TokenValidator {
    config: AuthConfig,
    keys: KeySource,
}

impl TokenValidator {
    /// Erzeugt einen Prüfer mit JWKS-Cache.
    ///
    /// `ca_cert_path` ergänzt optional die Vertrauenswurzel für das interne
    /// HTTPS des IdP; ohne Pfad gelten die System-Wurzeln. Der JWKS-Prefetch
    /// läuft als Hintergrund-Task und setzt eine aktive Tokio-Runtime voraus.
    pub fn new(config: AuthConfig, ca_cert_path: Option<&str>) -> Result<Self, AuthError> {
        let cache = Arc::new(JwksCache::new(
            config.jwks_url.clone(),
            config.jwks_ttl,
            ca_cert_path,
        )?);
        // Prefetch: das JWKS wird bereits beim Start im Hintergrund geladen,
        // damit der erste Request nicht auf den langsamen IdP wartet (TASK-98).
        cache.spawn_refresh();
        Ok(Self {
            config,
            keys: KeySource::Remote(cache),
        })
    }

    /// Erzeugt einen Prüfer mit festem JWK-Set (Tests, statische Schlüssel).
    pub fn with_jwks(config: AuthConfig, jwks: JwkSet) -> Self {
        Self {
            config,
            keys: KeySource::Static(jwks),
        }
    }

    /// Validiert ein Bearer-Token und liefert die Identität.
    ///
    /// Geprüft werden Typ `at+jwt`, Signatur gegen das JWKS, `iss`, `exp`,
    /// die eigene Audience und ein nicht leerer `sub`. Ein `id_token`
    /// (`typ` ungleich `at+jwt`) wird vor jeder Schlüsselsuche abgelehnt.
    pub async fn validate(&self, token: &str) -> Result<Identity, AuthError> {
        let header = decode_header(token)
            .map_err(|err| AuthError::new(format!("Token-Header ist ungültig: {err}")))?;
        if header.typ.as_deref() != Some(ACCESS_TOKEN_TYPE) {
            return Err(AuthError::new(
                "Nur Access-Tokens mit typ 'at+jwt' werden akzeptiert; ein id_token ist als Bearer-Token nicht zulässig.",
            ));
        }
        if !is_asymmetric(header.alg) {
            return Err(AuthError::new(format!(
                "Signaturalgorithmus {:?} wird nicht akzeptiert.",
                header.alg
            )));
        }
        let kid = header
            .kid
            .as_deref()
            .ok_or_else(|| AuthError::new("Der Token-Header enthält keine kid."))?;
        let key = self.keys.key_for(kid).await?;

        let mut validation = Validation::new(header.alg);
        validation.set_issuer(&[self.config.issuer.as_str()]);
        validation.set_audience(&[self.config.audience.as_str()]);
        validation.leeway = self.config.leeway_secs;
        validation.required_spec_claims = ["exp", "iss", "aud", "sub"]
            .into_iter()
            .map(str::to_string)
            .collect();

        let data = decode::<Map<String, Value>>(token, &key, &validation)
            .map_err(|err| AuthError::new(format!("Token ist ungültig: {err}")))?;
        Identity::from_claims(&data.claims, &self.config)
    }
}

/// Nur asymmetrische Signaturverfahren; HMAC wird ausgeschlossen.
fn is_asymmetric(algorithm: Algorithm) -> bool {
    matches!(
        algorithm,
        Algorithm::RS256
            | Algorithm::RS384
            | Algorithm::RS512
            | Algorithm::PS256
            | Algorithm::PS384
            | Algorithm::PS512
            | Algorithm::ES256
            | Algorithm::ES384
            | Algorithm::EdDSA
    )
}

/// Holt einen Token für den OTLP-Collector per `client_credentials`.
///
/// Die Audience ist `otlp-collector` (ADR-002 Entscheidung 5/6). Der Token
/// geht als Bearer an den OTLP-Export.
pub async fn collector_token(
    token_url: &str,
    client_id: &str,
    client_secret: Option<&str>,
    audience: &str,
    ca_cert_path: Option<&str>,
) -> Result<String, AuthError> {
    let mut builder = reqwest::Client::builder()
        .connect_timeout(JWKS_HTTP_TIMEOUT)
        .timeout(JWKS_HTTP_TIMEOUT);
    if let Some(path) = ca_cert_path {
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
    let mut form = vec![
        ("grant_type", "client_credentials"),
        ("audience", audience),
        ("client_id", client_id),
    ];
    if let Some(secret) = client_secret {
        form.push(("client_secret", secret));
    }
    let response = client
        .post(token_url)
        .form(&form)
        .send()
        .await
        .map_err(|err| AuthError::new(format!("IdP nicht erreichbar: {err}")))?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|err| AuthError::new(format!("IdP-Antwort konnte nicht gelesen werden: {err}")))?;
    if !status.is_success() {
        return Err(AuthError::new(format!(
            "IdP antwortet mit Status {status} beim Collector-Token."
        )));
    }
    let value: Value = serde_json::from_str(&text)
        .map_err(|err| AuthError::new(format!("IdP-Antwort ist kein gültiges JSON: {err}")))?;
    value
        .get("access_token")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(str::to_string)
        .ok_or_else(|| AuthError::new("Die IdP-Antwort enthält kein access_token."))
}

/// Liest das Bearer-Token aus dem `Authorization`-Header.
pub fn bearer_token(headers: &HeaderMap) -> Result<&str, AuthError> {
    let value = headers
        .get(header::AUTHORIZATION)
        .ok_or_else(|| AuthError::new("Der Authorization-Header fehlt."))?;
    let value = value
        .to_str()
        .map_err(|_| AuthError::new("Der Authorization-Header ist kein gültiges ASCII."))?;
    let (scheme, token) = value
        .split_once(' ')
        .ok_or_else(|| AuthError::new("Der Authorization-Header ist kein Bearer-Token."))?;
    if !scheme.eq_ignore_ascii_case("Bearer") {
        return Err(AuthError::new(
            "Der Authorization-Header ist kein Bearer-Token.",
        ));
    }
    let token = token.trim();
    if token.is_empty() {
        return Err(AuthError::new("Das Bearer-Token ist leer."));
    }
    Ok(token)
}

/// axum-Middleware: verlangt ein gültiges Bearer-Token.
///
/// Bei fehlender oder ungültiger Identität antwortet sie mit `401` und
/// `WWW-Authenticate`. Die geprüfte [`Identity`] liegt danach in den
/// Request-Extensions.
pub async fn require_auth(
    State(validator): State<Arc<TokenValidator>>,
    mut request: Request,
    next: Next,
) -> Response {
    let token = match bearer_token(request.headers()) {
        Ok(token) => token.to_string(),
        Err(err) => return unauthorized(&err.to_string()),
    };
    match validator.validate(&token).await {
        Ok(identity) => {
            request.extensions_mut().insert(identity);
            next.run(request).await
        }
        Err(err) => unauthorized(&err.to_string()),
    }
}

/// Baut die `401`-Antwort mit Challenge und JSON-Fehlerform.
fn unauthorized(detail: &str) -> Response {
    let body = serde_json::json!({ "detail": detail }).to_string();
    let mut response = (StatusCode::UNAUTHORIZED, body).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_static("Bearer realm=\"calculator-backend\""),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> AuthConfig {
        AuthConfig::new(
            "https://localhost:8140/auth/v1/",
            "https://localhost:8140/auth/v1/.well-known/jwks.json",
            "backend",
        )
    }

    #[test]
    fn bearer_token_accepts_case_insensitive_scheme() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("bearer abc"),
        );
        assert_eq!(bearer_token(&headers).unwrap(), "abc");
    }

    #[test]
    fn bearer_token_rejects_missing_and_foreign_scheme() {
        let headers = HeaderMap::new();
        assert!(bearer_token(&headers).is_err());

        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_static("Basic abc"));
        assert!(bearer_token(&headers).is_err());
    }

    #[test]
    fn identity_uses_claim_name_and_falls_back_to_sub() {
        let claims: Map<String, Value> = serde_json::from_str(
            r#"{"sub":"user-1","preferred_username":"User Eins","roles":["user"]}"#,
        )
        .unwrap();
        let identity = Identity::from_claims(&claims, &config()).unwrap();
        assert_eq!(identity.sub, "user-1");
        assert_eq!(identity.name, "User Eins");
        assert!(!identity.is_admin());

        let claims: Map<String, Value> = serde_json::from_str(r#"{"sub":"user-1"}"#).unwrap();
        assert_eq!(
            Identity::from_claims(&claims, &config()).unwrap().name,
            "user-1"
        );
    }

    #[test]
    fn roles_accept_array_and_space_separated_string() {
        assert_eq!(
            parse_roles(Some(&serde_json::json!(["admin", "user"])), "roles").unwrap(),
            vec!["admin".to_string(), "user".to_string()]
        );
        assert_eq!(
            parse_roles(Some(&serde_json::json!("admin user")), "roles").unwrap(),
            vec!["admin".to_string(), "user".to_string()]
        );
        assert!(parse_roles(Some(&serde_json::json!(42)), "roles").is_err());
    }

    #[tokio::test]
    async fn id_token_is_rejected_before_key_lookup() {
        // Header mit typ "JWT" (id_token), Payload und Signatur sind beliebig.
        let token =
            "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6ImtvIn0.eyJzdWIiOiJ1c2VyLTEifQ.c2ln";
        let validator = TokenValidator::with_jwks(config(), JwkSet::default());
        let err = validator.validate(token).await.unwrap_err();
        assert!(err.to_string().contains("id_token"), "{err}");
    }
}
