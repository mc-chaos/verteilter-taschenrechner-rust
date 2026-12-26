//! Binär des Backends `calc-backend`.
//!
//! Ohne Argument startet der Server: Er baut die Konfiguration, die echten
//! Adapter (`PostgresStore`, `RedisPublisher`) und den Worker auf, bindet den
//! axum-Router an die konfigurierte Adresse und fährt bei `SIGINT`/`SIGTERM`
//! kontrolliert herunter (Signal plus `Worker::shutdown`, das laufende Tasks
//! abwartet).
//!
//! Mit dem Subkommando `migrate` führt das Binär stattdessen die SQL-
// Migrationen aus `MIGRATIONS_DIR` gegen `database_url` aus und beendet sich;
// es startet dabei keinen Server.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::TcpListener;

use calc_backend::adapters::{PostgresStore, RedisPublisher};
use calc_backend::auth::{AuthConfig, TokenValidator};
use calc_backend::config::Config;
use calc_backend::grpc::{serve_grpc_with_shutdown, GrpcState};
use calc_backend::migrate::{self, DEFAULT_MIGRATIONS_DIR};
use calc_backend::server::{router_with_auth, AppState};
use calc_backend::worker::{Worker, WorkerLimits};

#[tokio::main]
async fn main() {
    match std::env::args().nth(1).as_deref() {
        None => run_server().await,
        Some("migrate") => run_migrate().await,
        Some(other) => {
            eprintln!("Unbekanntes Subkommando {other:?}. Erlaubt ist nur: migrate.");
            std::process::exit(2);
        }
    }
}

/// Führt die SQL-Migrationen aus und beendet den Prozess.
async fn run_migrate() {
    let config = match Config::from_env() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Konfiguration ungültig: {err}");
            std::process::exit(1);
        }
    };
    let migrations_dir = std::env::var("MIGRATIONS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_MIGRATIONS_DIR));

    if let Err(err) = migrate::run(&config.database_url, &migrations_dir).await {
        eprintln!("Migration fehlgeschlagen: {err}");
        std::process::exit(1);
    }
}

/// Startet den SOAP-Server, bis ein Beendigungssignal kommt.
async fn run_server() {
    let config = match Config::from_env() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Konfiguration ungültig: {err}");
            std::process::exit(1);
        }
    };

    // Collector-Token per client_credentials (Audience otlp-collector). Fehlt
    // er, bleibt der Export ohne Bearer; der Fehler ist sichtbar.
    let collector_token = match config.oidc_collector_client_id.as_deref() {
        Some(client_id) => {
            let token_url = config.oidc_token_url.clone().unwrap_or_else(|| {
                format!("{}/oidc/token", config.oidc_issuer.trim_end_matches('/'))
            });
            match calc_backend::auth::collector_token(
                &token_url,
                client_id,
                config.oidc_collector_client_secret.as_deref(),
                &config.oidc_collector_audience,
                config.oidc_ca_cert_path.as_deref(),
            )
            .await
            {
                Ok(token) => Some(token),
                Err(err) => {
                    eprintln!("Collector-Token nicht verfügbar: {err}");
                    None
                }
            }
        }
        None => None,
    };

    // OTLP-Export für Traces, Metriken und Logs. Scheitert der Aufbau, läuft
    // der Dienst mit der In-Process-Telemetrie weiter; der Fehler ist sichtbar.
    let otlp = match calc_core::otlp::init_with_bearer(
        calc_core::otlp::ExportConfig::from_env("calculator-backend"),
        collector_token.as_deref(),
    ) {
        Ok(export) => Some(export),
        Err(err) => {
            eprintln!("OTLP-Export nicht verfügbar: {err}");
            None
        }
    };

    let store = match PostgresStore::new(&config.database_url) {
        Ok(store) => store,
        Err(err) => {
            eprintln!("PostgreSQL-Pool konnte nicht erstellt werden: {err}");
            std::process::exit(1);
        }
    };

    let publisher = match RedisPublisher::new(&config.redis_url) {
        Ok(publisher) => publisher,
        Err(err) => {
            eprintln!("Redis-Verbindung fehlgeschlagen: {err}");
            std::process::exit(1);
        }
    };

    let worker = Arc::new(
        Worker::new(
            Arc::new(store),
            Arc::new(publisher),
            WorkerLimits {
                max_concurrency: config.worker_max_concurrency,
                max_pending: config.worker_max_pending,
            },
        )
        .with_result_wait(Duration::from_millis(config.result_wait_timeout_ms)),
    );

    let mut auth_config = AuthConfig::new(
        config.oidc_issuer.clone(),
        config.oidc_jwks_url.clone(),
        config.oidc_audience.clone(),
    );
    auth_config.roles_claim = config.oidc_roles_claim.clone();
    auth_config.name_claim = config.oidc_name_claim.clone();
    let validator = match TokenValidator::new(auth_config, config.oidc_ca_cert_path.as_deref()) {
        Ok(validator) => Arc::new(validator),
        Err(err) => {
            eprintln!("Token-Validierung konnte nicht eingerichtet werden: {err}");
            std::process::exit(1);
        }
    };

    let state = AppState {
        worker: Some(Arc::clone(&worker)),
        soap_endpoint: config.soap_endpoint,
    };

    let grpc_state = GrpcState {
        worker: Some(Arc::clone(&worker)),
        validator: Arc::clone(&validator),
    };

    let listener = match TcpListener::bind(&config.bind_addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("Bind an {} fehlgeschlagen: {err}", config.bind_addr);
            std::process::exit(1);
        }
    };

    let grpc_listener = match TcpListener::bind(&config.grpc_bind_addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("Bind an {} fehlgeschlagen: {err}", config.grpc_bind_addr);
            std::process::exit(1);
        }
    };

    let http_server = axum::serve(listener, router_with_auth(state, validator))
        .with_graceful_shutdown(shutdown_signal());
    let grpc_server = serve_grpc_with_shutdown(grpc_listener, grpc_state, shutdown_signal());

    tokio::select! {
        result = http_server => {
            if let Err(err) = result {
                eprintln!("HTTP-Server ist fehlgeschlagen: {err}");
            }
        }
        result = grpc_server => {
            if let Err(err) = result {
                eprintln!("gRPC-Server ist fehlgeschlagen: {err}");
            }
        }
    }

    worker.shutdown().await;

    if let Some(otlp) = otlp {
        otlp.shutdown();
    }
}

/// Löst das kontrollierte Herunterfahren bei `SIGINT`/`SIGTERM` aus.
async fn shutdown_signal() {
    let ctrl_c = async {
        if tokio::signal::ctrl_c().await.is_err() {
            // Signal-Handler nicht verfügbar; Server läuft weiter.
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
