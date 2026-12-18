//! Redis-XREAD-Adapter des Frontends (`calc_frontend::redis_reader`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use calc_core::redis_stream::{
    error_code, field, status, stream_key, XREAD_BLOCK_MILLIS, XREAD_START_ID,
};

use crate::ports::{RedisError, ResultReader, StreamOutcome, StreamResult};

/// Mindestgröße des Redis-Pools in Verbindungen (`docs/SPECS.md` §5:
/// „Der Redis-Pool hat mindestens 32 Verbindungen.").
pub const REDIS_POOL_SIZE: usize = 32;

/// Baut das exakte XREAD-Kommando aus `docs/SPECS.md` §5:
/// `XREAD COUNT 1 BLOCK 5000 STREAMS calc:result:<id> 0-0`.
pub fn xread_args(calculation_id: &str) -> Vec<String> {
    vec![
        "XREAD".to_string(),
        "COUNT".to_string(),
        "1".to_string(),
        "BLOCK".to_string(),
        XREAD_BLOCK_MILLIS.to_string(),
        "STREAMS".to_string(),
        stream_key(calculation_id),
        XREAD_START_ID.to_string(),
    ]
}

/// Liest Stream-Ergebnisse über einen Pool gemultiplexter
/// Redis-Verbindungen (Round-Robin).
pub struct RedisStreamReader {
    conns: Vec<redis::aio::MultiplexedConnection>,
    next: AtomicUsize,
}

impl RedisStreamReader {
    /// Verbindet sich mit Redis, baut den Pool und liefert einen Reader.
    pub async fn new(redis_url: &str) -> Result<Self, RedisError> {
        let client = redis::Client::open(redis_url)
            .map_err(|err| RedisError::new(format!("Ungültige Redis-URL: {err}")))?;
        let mut conns = Vec::with_capacity(REDIS_POOL_SIZE);
        for _ in 0..REDIS_POOL_SIZE {
            let conn = client
                .get_multiplexed_async_connection()
                .await
                .map_err(|err| {
                    RedisError::new(format!("Redis-Verbindung fehlgeschlagen: {err}"))
                })?;
            conns.push(conn);
        }
        Ok(Self {
            conns,
            next: AtomicUsize::new(0),
        })
    }

    /// Wählt die nächste Pool-Verbindung im Round-Robin-Verfahren.
    fn next_connection(&self) -> redis::aio::MultiplexedConnection {
        let index = self.next.fetch_add(1, Ordering::Relaxed) % self.conns.len();
        self.conns[index].clone()
    }
}

#[async_trait]
impl ResultReader for RedisStreamReader {
    async fn read_result(&self, calculation_id: &str) -> Result<StreamOutcome, RedisError> {
        let args = xread_args(calculation_id);
        let mut cmd = redis::cmd("XREAD");
        for arg in &args[1..] {
            cmd.arg(arg);
        }
        let mut conn = self.next_connection();
        let value: redis::Value = cmd.query_async(&mut conn).await.map_err(|err| {
            RedisError::new(format!(
                "Der Redis-Stream konnte nicht gelesen werden: {err}"
            ))
        })?;
        Ok(parse_xread(value, calculation_id))
    }
}

/// Wandelt die rohe XREAD-Antwort in ein `StreamOutcome` um.
fn parse_xread(value: redis::Value, calculation_id: &str) -> StreamOutcome {
    let redis::Value::Array(streams) = value else {
        return StreamOutcome::Timeout;
    };
    for stream in &streams {
        let redis::Value::Array(parts) = stream else {
            continue;
        };
        let Some(entries) = parts.get(1) else {
            continue;
        };
        let redis::Value::Array(entries) = entries else {
            continue;
        };
        if let Some(first) = entries.first() {
            return outcome_from_fields(&fields_of_entry(first), calculation_id);
        }
    }
    StreamOutcome::Timeout
}

/// Liest die Feld-Wert-Paare eines Stream-Eintrags.
fn fields_of_entry(entry: &redis::Value) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let redis::Value::Array(parts) = entry else {
        return map;
    };
    let Some(fields) = parts.get(1) else {
        return map;
    };
    let redis::Value::Array(pairs) = fields else {
        return map;
    };
    let mut index = 0;
    while index + 1 < pairs.len() {
        if let (Some(key), Some(value)) = (value_str(&pairs[index]), value_str(&pairs[index + 1])) {
            map.insert(key.to_string(), value.to_string());
        }
        index += 2;
    }
    map
}

/// Liefert den Text eines Redis-`Value` (Bulk- oder Simple-String).
fn value_str(value: &redis::Value) -> Option<&str> {
    match value {
        redis::Value::BulkString(bytes) => std::str::from_utf8(bytes).ok(),
        redis::Value::SimpleString(text) => Some(text.as_str()),
        _ => None,
    }
}

/// Baut aus den Stream-Feldern ein `StreamOutcome`.
///
/// Ein Fehlerereignis wird am `error_code` unterschieden: `PUBLISH_ERROR`
/// ist ein Publikationsfehler, jeder andere Code ein Rechenfehler.
pub fn outcome_from_fields(
    fields: &HashMap<String, String>,
    calculation_id: &str,
) -> StreamOutcome {
    match fields.get(field::STATUS).map(|status| status.as_str()) {
        Some(status::ERROR) => match fields.get(field::ERROR_CODE).map(|code| code.as_str()) {
            Some(error_code::PUBLISH) => StreamOutcome::PublicationErrorEvent,
            _ => StreamOutcome::ErrorEvent,
        },
        Some(status::OK) => StreamOutcome::Result(StreamResult {
            calculation_id: fields
                .get(field::CALCULATION_ID)
                .cloned()
                .unwrap_or_else(|| calculation_id.to_string()),
            operand_a: fields.get(field::OPERAND_A).cloned().unwrap_or_default(),
            operator: fields.get(field::OPERATOR).cloned().unwrap_or_default(),
            operand_b: fields.get(field::OPERAND_B).cloned().unwrap_or_default(),
            result: fields.get(field::RESULT).cloned().unwrap_or_default(),
            created_at: fields.get(field::CREATED_AT).cloned().unwrap_or_default(),
            traceparent: fields.get(field::TRACEPARENT).cloned().unwrap_or_default(),
        }),
        _ => StreamOutcome::Timeout,
    }
}
