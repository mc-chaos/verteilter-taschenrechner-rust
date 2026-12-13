//! PostgreSQL-Verlaufs-Adapter des Frontends (`calc_frontend::db_reader`).

use async_trait::async_trait;
use deadpool_postgres::{Config as PgConfig, Pool, Runtime as PgRuntime};
use tokio_postgres::NoTls;

use calc_core::otel::{sqlcommenter_comment, TraceParent};

use crate::ports::{HistoryEntry, HistoryError, HistoryReader};

/// SQL für die zehn neuesten Einträge (docs/SPECS.md §3/§5): sortiert nach
/// `created_at DESC, id DESC`, begrenzt auf zehn Zeilen. `trim_scale`
/// normalisiert die NUMERIC-Werte auf Festkommadarstellung ohne Endnullen.
pub const LATEST_QUERY: &str = "SELECT calculation_id::text, \
trim_scale(operand_a)::text AS operand_a, operator, \
trim_scale(operand_b)::text AS operand_b, trim_scale(result)::text AS result, \
to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS created_at \
FROM calculations ORDER BY created_at DESC, id DESC LIMIT 10";

/// Liest den Verlauf über einen `deadpool-postgres`-Pool.
pub struct PostgresHistoryReader {
    pool: Pool,
}

impl PostgresHistoryReader {
    /// Erzeugt einen Reader aus einer PostgreSQL-URL.
    pub fn new(database_url: &str) -> Result<Self, HistoryError> {
        let mut config = PgConfig::new();
        config.url = Some(database_url.to_string());
        let pool = config
            .create_pool(Some(PgRuntime::Tokio1), NoTls)
            .map_err(|err| {
                HistoryError::new(format!(
                    "PostgreSQL-Pool konnte nicht erstellt werden: {err}"
                ))
            })?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl HistoryReader for PostgresHistoryReader {
    async fn latest(&self) -> Result<Vec<HistoryEntry>, HistoryError> {
        self.latest_with_trace(None).await
    }

    async fn latest_with_trace(
        &self,
        traceparent: Option<&TraceParent>,
    ) -> Result<Vec<HistoryEntry>, HistoryError> {
        let client = self.pool.get().await.map_err(|err| {
            HistoryError::new(format!("PostgreSQL-Verbindung fehlgeschlagen: {err}"))
        })?;
        let mut query = String::from(LATEST_QUERY);
        if let Some(traceparent) = traceparent {
            query.push(' ');
            query.push_str(&sqlcommenter_comment(traceparent));
        }
        let rows = client.query(query.as_str(), &[]).await.map_err(|err| {
            HistoryError::new(format!("Verlauf konnte nicht gelesen werden: {err}"))
        })?;
        Ok(rows
            .iter()
            .map(|row| HistoryEntry {
                calculation_id: row.get(0),
                operand_a: row.get(1),
                operator: row.get(2),
                operand_b: row.get(3),
                result: row.get(4),
                created_at: row.get(5),
            })
            .collect())
    }
}
