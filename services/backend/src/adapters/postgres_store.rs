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
use crate::ports::{
    operator_symbol, CalculationStore, CompletionStatus, Owner, StoreError, StoredCalculation,
};
use calc_core::otel::{sqlcommenter_comment, TraceParent};
use calc_core::Decimal;

/// Retention der Rolle `user`: nur die neuesten 10 je Eigentümer behalten.
///
/// Läuft in derselben Transaktion wie der Insert, nach dem Advisory-Lock auf
/// `owner_sub` (docs/design-auth.md §10). `admin` wird nie getrimmt.
const RETENTION_SQL: &str = "DELETE FROM calculations \
     WHERE owner_sub = $1 \
       AND id IN ( \
           SELECT id FROM ( \
               SELECT id, ROW_NUMBER() OVER ( \
                   PARTITION BY owner_sub ORDER BY created_at DESC, id DESC \
               ) AS rn \
               FROM calculations WHERE owner_sub = $1 \
           ) AS ranked \
           WHERE rn > 10 \
       )";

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
            // Die Parameter kommen als Rust-String. Ein direkter Cast auf
            // uuid/numeric wuerde den Parametertyp schon im Prepared Statement
            // festlegen; tokio-postgres kann String nicht dafuer serialisieren.
            // Der Zwischenschritt ueber text laesst PostgreSQL den Wert casten.
            "INSERT INTO calculations (calculation_id, operand_a, operator, operand_b, result) \
             VALUES ($1::text::uuid, $2::text::numeric, $3, $4::text::numeric, $5::text::numeric) \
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

    async fn insert_owned(
        &self,
        calc: &ValidatedCalculation,
        result: &Decimal,
        owner: &Owner,
        status: CompletionStatus,
    ) -> Result<StoredCalculation, StoreError> {
        let mut client = self.pool.get().await.map_err(|err| {
            StoreError::new(format!("PostgreSQL-Verbindung fehlgeschlagen: {err}"))
        })?;
        let tx = client.transaction().await.map_err(|err| {
            StoreError::new(format!("Transaktion konnte nicht gestartet werden: {err}"))
        })?;

        // Ein Advisory-Lock je Eigentümer serialisiert Insert und Retention,
        // damit parallele Inserts desselben Nutzers nicht über zehn Zeilen
        // hinauslaufen. Für admin entfällt die Retention und damit der Lock.
        if !owner.is_admin {
            tx.execute(
                "SELECT pg_advisory_xact_lock(hashtextextended($1, 0))",
                &[&owner.sub],
            )
            .await
            .map_err(|err| StoreError::new(format!("Advisory-Lock fehlgeschlagen: {err}")))?;
        }

        let calculation_id = calc.calculation_id().to_string();
        let operand_a = calc.operand_a().to_canonical_string();
        let operator = operator_symbol(calc.operator()).to_string();
        let operand_b = calc.operand_b().to_canonical_string();
        let result_str = result.to_canonical_string();
        let status_str = status.as_str();

        let row = tx
            .query_one(
                "INSERT INTO calculations (calculation_id, operand_a, operator, operand_b, result, owner_sub, owner_name, status) \
                 VALUES ($1::text::uuid, $2::text::numeric, $3, $4::text::numeric, $5::text::numeric, $6, $7, $8) \
                 RETURNING to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')::text",
                &[
                    &calculation_id,
                    &operand_a,
                    &operator,
                    &operand_b,
                    &result_str,
                    &owner.sub,
                    &owner.name,
                    &status_str,
                ],
            )
            .await
            .map_err(|err| {
                StoreError::new(format!("Berechnung konnte nicht gespeichert werden: {err}"))
            })?;

        let created_at: String = row.get(0);

        if !owner.is_admin {
            tx.execute(RETENTION_SQL, &[&owner.sub])
                .await
                .map_err(|err| StoreError::new(format!("Retention fehlgeschlagen: {err}")))?;
        }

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

    async fn set_status(
        &self,
        calculation_id: &str,
        status: CompletionStatus,
    ) -> Result<(), StoreError> {
        let client = self.pool.get().await.map_err(|err| {
            StoreError::new(format!("PostgreSQL-Verbindung fehlgeschlagen: {err}"))
        })?;
        let status_str = status.as_str();
        let updated = client
            .execute(
                "UPDATE calculations SET status = $2 WHERE calculation_id = $1::text::uuid",
                &[&calculation_id, &status_str],
            )
            .await
            .map_err(|err| {
                StoreError::new(format!("Status konnte nicht geändert werden: {err}"))
            })?;
        if updated == 0 {
            return Err(StoreError::new(format!(
                "Eintrag '{calculation_id}' wurde für die Statusänderung nicht gefunden."
            )));
        }
        Ok(())
    }
}
