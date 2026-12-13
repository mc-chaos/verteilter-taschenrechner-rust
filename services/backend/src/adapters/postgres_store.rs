//! PostgreSQL-Adapter des Backends (`calc_backend::adapters::postgres_store`).
//!
//! `PostgresStore` persistiert eine validierte Berechnung über einen
//! `deadpool-postgres`-Pool in einer eigenen Transaktion und committet, bevor
//! der Datensatz zurückgegeben wird (docs/SPECS.md §5: „erst Store, dann
//! Publish“).

use async_trait::async_trait;
use deadpool_postgres::{Config as PgConfig, Pool, Runtime as PgRuntime};
use tokio_postgres::NoTls;

use crate::domain::ValidatedCalculation;
use crate::ports::{operator_symbol, CalculationStore, StoreError, StoredCalculation};
use calc_core::otel::{sqlcommenter_comment, TraceParent};
use calc_core::Decimal;

/// Persistiert Berechnungen in PostgreSQL.
pub struct PostgresStore {
    pool: Pool,
}

impl PostgresStore {
    /// Erzeugt einen Store aus einer PostgreSQL-URL.
    ///
    /// Der Pool wird lazy erstellt; die erste Verbindung entsteht beim ersten
    /// `insert`.
    pub fn new(database_url: &str) -> Result<Self, StoreError> {
        let mut config = PgConfig::new();
        config.url = Some(database_url.to_string());
        let pool = config
            .create_pool(Some(PgRuntime::Tokio1), NoTls)
            .map_err(|err| {
                StoreError::new(format!(
                    "PostgreSQL-Pool konnte nicht erstellt werden: {err}"
                ))
            })?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl CalculationStore for PostgresStore {
    async fn insert(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
    ) -> Result<StoredCalculation, StoreError> {
        self.insert_with_trace(calc, result, None).await
    }

    async fn insert_with_trace(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
        traceparent: Option<&TraceParent>,
    ) -> Result<StoredCalculation, StoreError> {
        let mut client = self.pool.get().await.map_err(|err| {
            StoreError::new(format!("PostgreSQL-Verbindung fehlgeschlagen: {err}"))
        })?;
        let tx = client.transaction().await.map_err(|err| {
            StoreError::new(format!("Transaktion konnte nicht gestartet werden: {err}"))
        })?;

        let calculation_id = calc.calculation_id().to_string();
        let operand_a = calc.operand_a().to_canonical_string();
        let operator = operator_symbol(calc.operator()).to_string();
        let operand_b = calc.operand_b().to_canonical_string();
        let result_str = result.to_canonical_string();

        let mut sql = String::from(
            "INSERT INTO calculations (calculation_id, operand_a, operator, operand_b, result) \
             VALUES ($1::uuid, $2::numeric, $3, $4::numeric, $5::numeric) \
             RETURNING to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')::text",
        );
        if let Some(traceparent) = traceparent {
            sql.push(' ');
            sql.push_str(&sqlcommenter_comment(traceparent));
        }

        let row = tx
            .query_one(
                sql.as_str(),
                &[
                    &calculation_id,
                    &operand_a,
                    &operator,
                    &operand_b,
                    &result_str,
                ],
            )
            .await
            .map_err(|err| {
                StoreError::new(format!("Berechnung konnte nicht gespeichert werden: {err}"))
            })?;

        let created_at: String = row.get(0);

        tx.commit()
            .await
            .map_err(|err| StoreError::new(format!("Commit fehlgeschlagen: {err}")))?;

        Ok(StoredCalculation {
            calculation_id,
            operand_a,
            operator,
            operand_b,
            result: result_str,
            created_at,
        })
    }
}
