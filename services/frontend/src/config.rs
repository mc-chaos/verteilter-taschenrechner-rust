//! Konfiguration des Frontends (`calc_frontend::config`).
//!
//! `Config` bündelt die Endpunkt- und Bind-Adressen. Alle sieben Felder sind
//! über ihren Feldnamen (als Map-Schlüssel bzw. Umgebungsvariable)
//! konfigurierbar; ohne Wert greifen die Defaults aus `docs/SPECS.md` §6.

use std::collections::HashMap;
use std::env;
use std::fmt;

const DEFAULT_BACKEND_SOAP_URL: &str = "http://backend:8001/ws/calculator";
const DEFAULT_REDIS_URL: &str = "redis://mq:6379";
const DEFAULT_DATABASE_URL: &str = "postgres://db:5432/calculations";
const DEFAULT_BIND_ADDR: &str = "0.0.0.0:8000";
const DEFAULT_OTLP_HTTP_ADDR: &str = "http://otel-collector:4318";
const DEFAULT_OTLP_GRPC_ADDR: &str = "0.0.0.0:4317";
const DEFAULT_COLLECTOR_GRPC_ADDR: &str = "otel-collector:4317";

/// Konfiguration des Frontends.
pub struct Config {
    /// SOAP-Endpunkt des Backends.
    pub backend_soap_url: String,
    /// Redis-Verbindungs-URL (Service `mq`).
    pub redis_url: String,
    /// PostgreSQL-Verbindungs-URL (Service `db`).
    pub database_url: String,
    /// Bind-Adresse des REST-Servers.
    pub bind_addr: String,
    /// OTLP-HTTP-Endpunkt des Collectors.
    pub otlp_http_addr: String,
    /// Bind-Adresse des OTLP-TCP-Relays (gRPC).
    pub otlp_grpc_addr: String,
    /// Ziel-Adresse des OTLP-TCP-Relays (Collector-gRPC).
    pub collector_grpc_addr: String,
}

/// Fehler beim Laden der Konfiguration.
#[derive(Debug)]
pub struct ConfigError {
    message: String,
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
    /// Die Schlüssel sind die Feldnamen (`backend_soap_url`, `redis_url`,
    /// `database_url`, `bind_addr`, `otlp_http_addr`, `otlp_grpc_addr`,
    /// `collector_grpc_addr`).
    pub fn from_map(map: &HashMap<String, String>) -> Result<Self, ConfigError> {
        Ok(Self {
            backend_soap_url: map
                .get("backend_soap_url")
                .cloned()
                .unwrap_or_else(|| DEFAULT_BACKEND_SOAP_URL.to_string()),
            redis_url: map
                .get("redis_url")
                .cloned()
                .unwrap_or_else(|| DEFAULT_REDIS_URL.to_string()),
            database_url: map
                .get("database_url")
                .cloned()
                .unwrap_or_else(|| DEFAULT_DATABASE_URL.to_string()),
            bind_addr: map
                .get("bind_addr")
                .cloned()
                .unwrap_or_else(|| DEFAULT_BIND_ADDR.to_string()),
            otlp_http_addr: map
                .get("otlp_http_addr")
                .cloned()
                .unwrap_or_else(|| DEFAULT_OTLP_HTTP_ADDR.to_string()),
            otlp_grpc_addr: map
                .get("otlp_grpc_addr")
                .cloned()
                .unwrap_or_else(|| DEFAULT_OTLP_GRPC_ADDR.to_string()),
            collector_grpc_addr: map
                .get("collector_grpc_addr")
                .cloned()
                .unwrap_or_else(|| DEFAULT_COLLECTOR_GRPC_ADDR.to_string()),
        })
    }

    /// Baut eine `Config` aus der Prozessumgebung.
    ///
    /// Liest exakt die sieben Feldnamen als Variablen; fehlende Variablen
    /// verwenden ihre Defaults.
    pub fn from_env() -> Result<Self, ConfigError> {
        let mut map = HashMap::new();
        for key in [
            "backend_soap_url",
            "redis_url",
            "database_url",
            "bind_addr",
            "otlp_http_addr",
            "otlp_grpc_addr",
            "collector_grpc_addr",
        ] {
            if let Ok(value) = env::var(key) {
                map.insert(key.to_string(), value);
            }
        }
        Self::from_map(&map)
    }
}
