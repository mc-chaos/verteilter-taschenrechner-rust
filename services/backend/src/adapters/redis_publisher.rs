//! Redis-Adapter des Backends (`calc_backend::adapters::redis_publisher`).
//!
//! `RedisPublisher` veröffentlicht Ergebnisse und Fehlerereignisse als
//! Redis-Streams. Geschrieben wird `XADD <key> MAXLEN 1 *` (exakte, nicht
//! approximative Länge) gefolgt von `EXPIRE <key> 60` in einer nicht-
//! transaktionalen Pipeline (docs/SPECS.md §5). Die Felder stammen aus den
//! Stream-Feldverträgen `result_stream_fields`/`error_stream_fields`.

use async_trait::async_trait;
use redis::aio::MultiplexedConnection;

use crate::ports::{
    error_stream_fields, result_stream_fields, PublishError, PublishedResult, ResultPublisher,
};

/// Veröffentlicht Ergebnisse und Fehlerereignisse als Redis-Streams.
pub struct RedisPublisher {
    conn: MultiplexedConnection,
}

impl RedisPublisher {
    /// Verbindet sich mit Redis und liefert einen Publisher.
    pub async fn new(redis_url: &str) -> Result<Self, PublishError> {
        let client = redis::Client::open(redis_url)
            .map_err(|err| PublishError::new(format!("Ungültige Redis-URL: {err}")))?;
        let conn = client
            .get_multiplexed_async_connection()
            .await
            .map_err(|err| PublishError::new(format!("Redis-Verbindung fehlgeschlagen: {err}")))?;
        Ok(Self { conn })
    }

    /// Schreibt `XADD` + `EXPIRE` als nicht-transaktionale Pipeline.
    async fn xadd(&self, key: &str, fields: &[(String, String)]) -> Result<(), PublishError> {
        let mut pipe = redis::pipe();
        pipe.cmd("XADD")
            .arg(key)
            .arg("MAXLEN")
            .arg("1")
            .arg("*")
            .arg(fields);
        pipe.cmd("EXPIRE").arg(key).arg(60);

        let mut conn = self.conn.clone();
        pipe.query_async::<()>(&mut conn)
            .await
            .map_err(|err| PublishError::new(format!("Redis-Pipeline fehlgeschlagen: {err}")))
    }
}

#[async_trait]
impl ResultPublisher for RedisPublisher {
    async fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError> {
        let key = result_key(&entry.calculation_id);
        let fields = result_stream_fields(entry);
        self.xadd(&key, &fields).await
    }

    async fn publish_error(
        &self,
        calculation_id: &str,
        traceparent: Option<&str>,
    ) -> Result<(), PublishError> {
        let key = result_key(calculation_id);
        let fields = error_stream_fields(calculation_id, traceparent);
        self.xadd(&key, &fields).await
    }
}

/// Stream-Key eines Auftrags (`calc:result:<calculation_id>`, SPECS §5).
fn result_key(calculation_id: &str) -> String {
    format!("calc:result:{calculation_id}")
}
