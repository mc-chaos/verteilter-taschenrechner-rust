//! Konfiguration des Backends (`calc_backend::config`).
//!
//! `Config` bündelt die Worker-Grenzen und die Verbindungs-/Endpunktwerte.
//! Die beiden Worker-Grenzen sind über die Umgebungsvariablen
//! `WORKER_MAX_CONCURRENCY` und `WORKER_MAX_PENDING` konfigurierbar
//! (Standard 16 bzw. 128); ungültige Zahlenwerte werden mit einem
//! `ConfigError` abgelehnt. Die übrigen Felder tragen sinnvolle Defaults und
//! können über eine `HashMap` übersteuert werden.

use std::collections::HashMap;
use std::env;
use std::fmt;

/// Standardwert für `worker_max_concurrency` (docs/SPECS.md §5).
pub const DEFAULT_WORKER_MAX_CONCURRENCY: usize = 16;
/// Standardwert für `worker_max_pending` (docs/SPECS.md §5).
pub const DEFAULT_WORKER_MAX_PENDING: usize = 128;

/// Standard-Datenbank-URL (Service-Name `db`, ohne Zugangsdaten).
const DEFAULT_DATABASE_URL: &str = "postgres://db:5432/calculations";
/// Standard-Redis-URL (Service-Name `mq`, ohne Zugangsdaten).
const DEFAULT_REDIS_URL: &str = "redis://mq:6379";
/// Standard-SOAP-Endpunkt für die WSDL.
const DEFAULT_SOAP_ENDPOINT: &str = "http://backend:8001/ws/calculator";
/// Standard-Bind-Adresse des SOAP-Servers.
const DEFAULT_BIND_ADDR: &str = "0.0.0.0:8001";
/// Standard-Bind-Adresse des gRPC-Servers (SPECS §4).
const DEFAULT_GRPC_BIND_ADDR: &str = "0.0.0.0:50051";
/// Standard-Issuer des IdP (ADR-002).
const DEFAULT_OIDC_ISSUER: &str = "https://localhost:8140/auth/v1/";
/// Standard-JWKS-Endpunkt (Rauthy 0.38: `/auth/v1/oidc/certs`).
const DEFAULT_OIDC_JWKS_URL: &str = "https://localhost:8140/auth/v1/oidc/certs";
/// Standard-Audience des Backends (ADR-002).
const DEFAULT_OIDC_AUDIENCE: &str = "backend";
/// Standard-Claim der Rollen.
const DEFAULT_OIDC_ROLES_CLAIM: &str = "roles";
/// Standard-Claim des Anzeigenamens.
const DEFAULT_OIDC_NAME_CLAIM: &str = "preferred_username";
/// Standard-Wartefenster auf ein Ergebnis in Millisekunden (SPECS §5).
const DEFAULT_RESULT_WAIT_TIMEOUT_MS: u64 = 5000;

/// Konfiguration des Backends.
pub struct Config {
    /// Maximal gleichzeitig ausgeführte Worker-Tasks.
    pub worker_max_concurrency: usize,
    /// Maximal angenommene, noch laufende Tasks.
    pub worker_max_pending: usize,
    /// PostgreSQL-Verbindungs-URL.
    pub database_url: String,
    /// Redis-Verbindungs-URL.
    pub redis_url: String,
    /// SOAP-Endpunkt, der in der WSDL veröffentlicht wird.
    pub soap_endpoint: String,
    /// Bind-Adresse des HTTP-Servers.
    pub bind_addr: String,
    /// Bind-Adresse des gRPC-Servers.
    pub grpc_bind_addr: String,
    /// Erwarteter Issuer des IdP.
    pub oidc_issuer: String,
    /// JWKS-Endpunkt des IdP.
    pub oidc_jwks_url: String,
    /// Erwartete Audience des Backends.
    pub oidc_audience: String,
    /// Claim-Name der Rollen.
    pub oidc_roles_claim: String,
    /// Claim-Name des Anzeigenamens.
    pub oidc_name_claim: String,
    /// Optionaler Pfad zur CA für das interne IdP-HTTPS.
    pub oidc_ca_cert_path: Option<String>,
    /// Optionaler Token-Endpunkt des IdP (`OIDC_TOKEN_URL`).
    pub oidc_token_url: Option<String>,
    /// Client-ID für den Collector-Token (`OIDC_COLLECTOR_CLIENT_ID`).
    pub oidc_collector_client_id: Option<String>,
    /// Client-Secret für den Collector-Token.
    pub oidc_collector_client_secret: Option<String>,
    /// Audience des OTLP-Collectors (`otlp-collector`).
    pub oidc_collector_audience: String,
    /// Wartefenster auf ein Ergebnis in Millisekunden.
    pub result_wait_timeout_ms: u64,
}

/// Fehler beim Laden der Konfiguration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    message: String,
}

impl ConfigError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Baut eine `Config` aus einer Schlüssel-Wert-Map.
    ///
    /// `WORKER_MAX_CONCURRENCY` und `WORKER_MAX_PENDING` werden als Zahlen
    /// geparst; die übrigen Schlüssel (`database_url`, `redis_url`,
    /// `soap_endpoint`, `bind_addr`) liefern Strings.
    pub fn from_map(map: &HashMap<String, String>) -> Result<Self, ConfigError> {
        let worker_max_concurrency = parse_usize(
            map.get("WORKER_MAX_CONCURRENCY"),
            DEFAULT_WORKER_MAX_CONCURRENCY,
            "WORKER_MAX_CONCURRENCY",
        )?;
        let worker_max_pending = parse_usize(
            map.get("WORKER_MAX_PENDING"),
            DEFAULT_WORKER_MAX_PENDING,
            "WORKER_MAX_PENDING",
        )?;
        let result_wait_timeout_ms = parse_positive_u64(
            map.get("RESULT_WAIT_TIMEOUT_MS"),
            DEFAULT_RESULT_WAIT_TIMEOUT_MS,
            "RESULT_WAIT_TIMEOUT_MS",
        )?;

        Ok(Self {
            worker_max_concurrency,
            worker_max_pending,
            database_url: map
                .get("database_url")
                .cloned()
                .unwrap_or_else(|| DEFAULT_DATABASE_URL.to_string()),
            redis_url: map
                .get("redis_url")
                .cloned()
                .unwrap_or_else(|| DEFAULT_REDIS_URL.to_string()),
            soap_endpoint: map
                .get("soap_endpoint")
                .cloned()
                .unwrap_or_else(|| DEFAULT_SOAP_ENDPOINT.to_string()),
            bind_addr: map
                .get("bind_addr")
                .cloned()
                .unwrap_or_else(|| DEFAULT_BIND_ADDR.to_string()),
            grpc_bind_addr: map
                .get("grpc_bind_addr")
                .cloned()
                .unwrap_or_else(|| DEFAULT_GRPC_BIND_ADDR.to_string()),
            oidc_issuer: map
                .get("OIDC_ISSUER")
                .cloned()
                .unwrap_or_else(|| DEFAULT_OIDC_ISSUER.to_string()),
            oidc_jwks_url: map
                .get("OIDC_JWKS_URL")
                .cloned()
                .unwrap_or_else(|| DEFAULT_OIDC_JWKS_URL.to_string()),
            oidc_audience: map
                .get("OIDC_AUDIENCE_BACKEND")
                .cloned()
                .unwrap_or_else(|| DEFAULT_OIDC_AUDIENCE.to_string()),
            oidc_roles_claim: map
                .get("OIDC_ROLES_CLAIM")
                .cloned()
                .unwrap_or_else(|| DEFAULT_OIDC_ROLES_CLAIM.to_string()),
            oidc_name_claim: map
                .get("OIDC_NAME_CLAIM")
                .cloned()
                .unwrap_or_else(|| DEFAULT_OIDC_NAME_CLAIM.to_string()),
            oidc_ca_cert_path: map.get("OIDC_CA_CERT_PATH").cloned(),
            oidc_token_url: map.get("OIDC_TOKEN_URL").cloned(),
            oidc_collector_client_id: map.get("OIDC_COLLECTOR_CLIENT_ID").cloned(),
            oidc_collector_client_secret: map.get("OIDC_COLLECTOR_CLIENT_SECRET").cloned(),
            oidc_collector_audience: map
                .get("OIDC_AUDIENCE_COLLECTOR")
                .cloned()
                .unwrap_or_else(|| "otlp-collector".to_string()),
            result_wait_timeout_ms,
        })
    }

    /// Baut eine `Config` aus der Prozessumgebung.
    ///
    /// Liest die Worker-Grenzen, das Wartefenster und die OIDC-Variablen; die
    /// übrigen Felder verwenden ihre Defaults.
    pub fn from_env() -> Result<Self, ConfigError> {
        let mut map = HashMap::new();
        for key in [
            "WORKER_MAX_CONCURRENCY",
            "WORKER_MAX_PENDING",
            "RESULT_WAIT_TIMEOUT_MS",
            "database_url",
            "redis_url",
            "grpc_bind_addr",
            "OIDC_ISSUER",
            "OIDC_JWKS_URL",
            "OIDC_AUDIENCE_BACKEND",
            "OIDC_ROLES_CLAIM",
            "OIDC_NAME_CLAIM",
            "OIDC_CA_CERT_PATH",
            "OIDC_TOKEN_URL",
            "OIDC_COLLECTOR_CLIENT_ID",
            "OIDC_COLLECTOR_CLIENT_SECRET",
            "OIDC_AUDIENCE_COLLECTOR",
        ] {
            if let Ok(value) = env::var(key) {
                map.insert(key.to_string(), value);
            }
        }
        Self::from_map(&map)
    }
}

/// Parst einen `usize`-Wert aus einer optionalen Map-Zeile.
fn parse_usize(value: Option<&String>, default: usize, key: &str) -> Result<usize, ConfigError> {
    match value {
        None => Ok(default),
        Some(raw) => raw.parse::<usize>().map_err(|_| {
            ConfigError::new(format!("{key} muss eine ganze Zahl sein, war: {raw:?}"))
        }),
    }
}

/// Parst einen positiven `u64`-Wert aus einer optionalen Map-Zeile.
fn parse_positive_u64(value: Option<&String>, default: u64, key: &str) -> Result<u64, ConfigError> {
    match value {
        None => Ok(default),
        Some(raw) => match raw.parse::<u64>() {
            Ok(parsed) if parsed > 0 => Ok(parsed),
            Ok(_) => Err(ConfigError::new(format!(
                "{key} muss größer als 0 sein, war: {raw:?}"
            ))),
            Err(_) => Err(ConfigError::new(format!(
                "{key} muss eine ganze Zahl sein, war: {raw:?}"
            ))),
        },
    }
}
