//! Frontend-Bibliothek `calc_frontend`: REST-API, SOAP-Client, Redis-XREAD,
//! PostgreSQL-Verlauf, Health und OTLP-Gateway (TASK-17).

pub mod api;
pub mod auth;
pub mod config;
pub mod db_reader;
pub mod otel;
pub mod ports;
pub mod redis_reader;
pub mod session;
pub mod soap_client;
pub mod telemetry;

/// Kürzt `text` UTF-8-sicher auf höchstens `limit` Bytes, ohne eine
/// Zeichengrenze zu zerteilen.
pub(crate) fn truncate_utf8(text: &str, limit: usize) -> &str {
    if text.len() <= limit {
        return text;
    }
    let mut end = limit;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
