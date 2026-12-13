//! Binär des Backends `calc-backend`.
//!
//! Baut die Konfiguration, die echten Adapter (`PostgresStore`,
//! `RedisPublisher`) und den Worker auf, bindet den axum-Router an die
//! konfigurierte Adresse und fährt bei `SIGINT`/`SIGTERM` kontrolliert
//! herunter (Signal plus `Worker::shutdown`, das laufende Tasks abwartet).

use std::sync::Arc;

use tokio::net::TcpListener;

use calc_backend::adapters::{PostgresStore, RedisPublisher};
use calc_backend::config::Config;
use calc_backend::server::{router, AppState};
use calc_backend::worker::{Worker, WorkerLimits};

#[tokio::main]
async fn main() {
    let config = match Config::from_env() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Konfiguration ungültig: {err}");
            std::process::exit(1);
        }
    };

    // OTLP-Export für Traces, Metriken und Logs. Scheitert der Aufbau, läuft
    // der Dienst mit der In-Process-Telemetrie weiter; der Fehler ist sichtbar.
    let otlp = match calc_core::otlp::init(calc_core::otlp::ExportConfig::from_env(
        "calculator-backend",
    )) {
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

    let publisher = match RedisPublisher::new(&config.redis_url).await {
        Ok(publisher) => publisher,
        Err(err) => {
            eprintln!("Redis-Verbindung fehlgeschlagen: {err}");
            std::process::exit(1);
        }
    };

    let worker = Arc::new(Worker::new(
        Arc::new(store),
        Arc::new(publisher),
        WorkerLimits {
            max_concurrency: config.worker_max_concurrency,
            max_pending: config.worker_max_pending,
        },
    ));

    let state = AppState {
        worker: Some(Arc::clone(&worker)),
        soap_endpoint: config.soap_endpoint,
    };

    let listener = match TcpListener::bind(&config.bind_addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("Bind an {} fehlgeschlagen: {err}", config.bind_addr);
            std::process::exit(1);
        }
    };

    axum::serve(listener, router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Server konnte nicht gestartet werden");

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
