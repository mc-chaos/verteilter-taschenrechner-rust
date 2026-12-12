//! Frontend-Bibliothek `calc_frontend`: REST-API, SOAP-Client, Redis-XREAD,
//! PostgreSQL-Verlauf, Health und OTLP-Gateway (TASK-17).

pub mod api;
pub mod config;
pub mod db_reader;
pub mod otel;
pub mod ports;
pub mod redis_reader;
pub mod soap_client;
