//! Backend-Bibliothek `calc_backend`.
//!
//! Enthält den fachlichen Backend-Vertrag aus TASK-16: die validierte
//! Berechnung (`domain`), die Port-Abstraktionen für Speicher und
//! Ergebnisveröffentlichung (`ports`), den asynchronen Worker (`worker`),
//! die SOAP-/WSDL-/Health-Handler samt axum-Router (`server`), die
//! Konfiguration (`config`) und die echten Infrastruktur-Adapter
//! (`adapters`).

pub mod adapters;
pub mod auth;
pub mod config;
pub mod domain;
pub mod grpc;
pub mod migrate;
pub mod ports;
pub mod server;
pub mod telemetry;
pub mod worker;
