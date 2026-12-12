//! Backend-Bibliothek `calc_backend`.
//!
//! Enthält den fachlichen Backend-Vertrag aus TASK-16: die validierte
//! Berechnung (`domain`), die Port-Abstraktionen für Speicher und
//! Ergebnisveröffentlichung (`ports`), den asynchronen Worker (`worker`) und
//! die SOAP-/WSDL-/Health-Handler (`server`).

pub mod domain;
pub mod ports;
pub mod server;
pub mod worker;
