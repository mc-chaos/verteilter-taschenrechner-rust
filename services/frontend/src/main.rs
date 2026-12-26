//! Binär des Frontends `calc-frontend`.
//!
//! Baut die Konfiguration, die echten Adapter (`GrpcBackendClient`,
//! `RedisStreamReader`, `PostgresHistoryReader`, `HttpOtelForwarder`) und den
//! Readiness-Prüfer auf, startet das OTLP-TCP-Relay (Port 4317), bindet den
//! axum-Router an die konfigurierte Adresse und fährt bei
//! `SIGINT`/`SIGTERM` kontrolliert herunter.

use std::sync::Arc;

use async_trait::async_trait;
use tokio::net::TcpListener;

use calc_frontend::api::{router_with_auth, AppState};
use calc_frontend::auth::{AuthConfig, AuthState, HttpOidcClient};
use calc_frontend::config::Config;
use calc_frontend::db_reader::PostgresHistoryReader;
use calc_frontend::grpc_client::GrpcBackendClient;
use calc_frontend::otel::{run_grpc_relay_with_restart, HttpOtelForwarder, OtelGateway};
use calc_frontend::ports::HealthChecker;
use calc_frontend::redis_reader::RedisStreamReader;

#[tokio::main]
async fn main() {
    let config = match Config::from_env() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Konfiguration ungültig: {err}");
            std::process::exit(1);
        }
    };

    // Authentifizierung ist Pflicht: Ohne Issuer, Client-ID und
    // Session-Secret startet der BFF nicht (kein stiller Fallback).
    let auth_config = match AuthConfig::from_env() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Authentifizierungs-Konfiguration ungültig: {err}");
            std::process::exit(1);
        }
    };
    let oidc = match HttpOidcClient::new(Arc::new(auth_config.clone())) {
        Ok(client) => Arc::new(client),
        Err(err) => {
            eprintln!("OIDC-Client konnte nicht erstellt werden: {err}");
            std::process::exit(1);
        }
    };
    // Collector-Token per client_credentials (Audience otlp-collector). Fehlt
    // er, bleibt der Export ohne Bearer; der Fehler ist sichtbar.
    let collector_token = match oidc.collector_token().await {
        Ok(token) => Some(token),
        Err(err) => {
            eprintln!("Collector-Token nicht verfügbar: {err}");
            None
        }
    };
    let auth = AuthState::new(auth_config, oidc);

    // OTLP-Export für Traces, Metriken und Logs. Scheitert der Aufbau, läuft
    // der Dienst mit der In-Process-Telemetrie weiter; der Fehler ist sichtbar.
    let otlp = match calc_core::otlp::init_with_bearer(
        calc_core::otlp::ExportConfig::from_env("calculator-frontend"),
        collector_token.as_deref(),
    ) {
        Ok(export) => Some(export),
        Err(err) => {
            eprintln!("OTLP-Export nicht verfügbar: {err}");
            None
        }
    };

    // OTLP-TCP-Relay (Port 4317 → Collector-gRPC) starten. Ein Connect-Fehler
    // beendet das Relay nicht dauerhaft: `run_grpc_relay_with_restart` startet
    // es mit begrenztem Backoff neu und meldet jeden Fehlschlag.
    let relay_bind = config.otlp_grpc_addr.clone();
    let relay_target = config.collector_grpc_addr.clone();
    tokio::spawn(async move {
        run_grpc_relay_with_restart(&relay_bind, &relay_target).await;
    });

    let backend_client = match GrpcBackendClient::new(config.backend_grpc_url.clone()) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("Backend-Client konnte nicht erstellt werden: {err}");
            std::process::exit(1);
        }
    };
    let result_reader = match RedisStreamReader::new(&config.redis_url).await {
        Ok(reader) => reader,
        Err(err) => {
            eprintln!("Redis-Reader konnte nicht erstellt werden: {err}");
            std::process::exit(1);
        }
    };
    let history_reader = match PostgresHistoryReader::new(&config.database_url) {
        Ok(reader) => reader,
        Err(err) => {
            eprintln!("Historien-Reader konnte nicht erstellt werden: {err}");
            std::process::exit(1);
        }
    };
    let otel_forwarder = match HttpOtelForwarder::new(config.otlp_http_addr.clone()) {
        Ok(forwarder) => match collector_token.clone() {
            Some(token) => forwarder.with_collector_token(token),
            None => forwarder,
        },
        Err(err) => {
            eprintln!("OTLP-Forwarder konnte nicht erstellt werden: {err}");
            std::process::exit(1);
        }
    };
    let health = match ServiceHealth::new(
        config.database_url.clone(),
        config.redis_url.clone(),
        config.collector_grpc_addr.clone(),
    )
    .await
    {
        Ok(health) => Arc::new(health),
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let state = AppState {
        backend_client: Some(Arc::new(backend_client)),
        result_reader: Some(Arc::new(result_reader)),
        history_reader: Some(Arc::new(history_reader)),
        health: Some(health),
        otel: Some(Arc::new(OtelGateway::new(Arc::new(otel_forwarder)))),
    };

    let listener = match TcpListener::bind(&config.bind_addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("Bind an {} fehlgeschlagen: {err}", config.bind_addr);
            std::process::exit(1);
        }
    };

    axum::serve(listener, router_with_auth(state, auth))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Server konnte nicht gestartet werden");

    if let Some(otlp) = otlp {
        otlp.shutdown();
    }
}

/// Readiness-Prüfer für Datenbank, Redis und Collector.
struct ServiceHealth {
    pool: deadpool_postgres::Pool,
    redis: redis::aio::MultiplexedConnection,
    collector_grpc_addr: String,
}

impl ServiceHealth {
    /// Baut den Prüfer aus den Verbindungsdaten.
    async fn new(
        database_url: String,
        redis_url: String,
        collector_grpc_addr: String,
    ) -> Result<Self, String> {
        let mut pg_config = deadpool_postgres::Config::new();
        pg_config.url = Some(database_url);
        let pool = pg_config
            .create_pool(
                Some(deadpool_postgres::Runtime::Tokio1),
                tokio_postgres::NoTls,
            )
            .map_err(|err| format!("PostgreSQL-Pool konnte nicht erstellt werden: {err}"))?;
        let redis_client =
            redis::Client::open(redis_url).map_err(|err| format!("Ungültige Redis-URL: {err}"))?;
        let redis = redis_client
            .get_multiplexed_async_connection()
            .await
            .map_err(|err| format!("Redis-Verbindung fehlgeschlagen: {err}"))?;
        Ok(Self {
            pool,
            redis,
            collector_grpc_addr,
        })
    }
}

#[async_trait]
impl HealthChecker for ServiceHealth {
    async fn db_ok(&self) -> bool {
        match self.pool.get().await {
            Ok(client) => client.simple_query("SELECT 1").await.is_ok(),
            Err(_) => false,
        }
    }

    async fn redis_ok(&self) -> bool {
        let mut conn = self.redis.clone();
        redis::cmd("PING")
            .query_async::<String>(&mut conn)
            .await
            .is_ok()
    }

    async fn collector_ok(&self) -> bool {
        tokio::net::TcpStream::connect(&self.collector_grpc_addr)
            .await
            .is_ok()
    }
}

/// Löst das kontrollierte Herunterfahren bei `SIGINT`/`SIGTERM` aus.
async fn shutdown_signal() {
    let ctrl_c = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
