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
        })
    }

    /// Baut eine `Config` aus der Prozessumgebung.
    ///
    /// Liest exakt `WORKER_MAX_CONCURRENCY` und `WORKER_MAX_PENDING`; die
    /// übrigen Felder verwenden ihre Defaults.
    pub fn from_env() -> Result<Self, ConfigError> {
        let mut map = HashMap::new();
        for key in ["WORKER_MAX_CONCURRENCY", "WORKER_MAX_PENDING"] {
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
