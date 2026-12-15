//! PostgreSQL-Verlaufs-Adapter des Frontends (`calc_frontend::db_reader`).

use async_trait::async_trait;
use deadpool_postgres::{Config as PgConfig, Pool, Runtime as PgRuntime};
use tokio_postgres::NoTls;

use calc_core::otel::{sqlcommenter_comment, TraceParent};

use crate::ports::{HistoryEntry, HistoryError, HistoryOwner, HistoryReader};

/// SQL für die zehn neuesten Einträge (docs/SPECS.md §3/§5): sortiert nach
/// `created_at DESC, id DESC`, begrenzt auf zehn Zeilen. `trim_scale`
/// normalisiert die NUMERIC-Werte auf Festkommadarstellung ohne Endnullen.
pub const LATEST_QUERY: &str = "SELECT calculation_id::text, \
trim_scale(operand_a)::text AS operand_a, operator, \
trim_scale(operand_b)::text AS operand_b, trim_scale(result)::text AS result, \
to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS created_at \
FROM calculations ORDER BY created_at DESC, id DESC LIMIT 10";

/// Anzeige-SQL fuer die Rolle `user`: neueste 10 eigene Eintraege
/// (`owner_sub = $1`, aus dem Token). Siehe `services/db/queries/history_user.sql`
/// und docs/design-auth.md Abschnitt 10.
pub const HISTORY_USER_QUERY: &str = "SELECT calculation_id::text, \
trim_scale(operand_a)::text AS operand_a, operator, \
trim_scale(operand_b)::text AS operand_b, trim_scale(result)::text AS result, \
to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS created_at \
FROM calculations WHERE owner_sub = $1 \
ORDER BY created_at DESC, id DESC LIMIT 10";

/// Anzeige-SQL fuer die Rolle `admin`: Union der neuesten 10 je Nutzer,
/// hoechstens 30 Zeilen. Siehe `services/db/queries/history_admin.sql`.
///
/// `$1` ist der `sub` des Admins. Fremde `timeout`-Eintraege werden
/// ausgefiltert, weil der Einzelabruf sie ebenfalls verweigert
/// (docs/SPECS.md §15, FR-06); eigene Eintraege bleiben sichtbar.
///
/// Die Sichtbarkeitsregel steht wie in `history_admin.sql` VOR dem Ranking:
/// Nach dem Ranking wuerden fremde `timeout`-Eintraege einen der 10 Plaetze je
/// Nutzer belegen und aeltere lesbare Eintraege verdraengen.
pub const HISTORY_ADMIN_QUERY: &str = "SELECT calculation_id::text, \
trim_scale(operand_a)::text AS operand_a, operator, \
trim_scale(operand_b)::text AS operand_b, trim_scale(result)::text AS result, \
to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS created_at \
FROM (SELECT *, ROW_NUMBER() OVER (PARTITION BY owner_sub \
ORDER BY created_at DESC, id DESC) AS rn FROM calculations \
WHERE owner_sub = $1 OR status <> 'timeout') AS ranked \
WHERE rn <= 10 \
ORDER BY ranked.created_at DESC, ranked.id DESC LIMIT 30";

/// Einzelabruf-SQL: `$1` ist die calculation_id, `$2` der sub aus dem Token,
/// `$3` die Admin-Rolle. Eigene Eintraege jeder Art sind lesbar; fremde nur
/// fuer `admin` und nur mit Status `done`/`error` (fremde `timeout` nie).
pub const RESULT_QUERY: &str = "SELECT calculation_id::text, \
trim_scale(operand_a)::text AS operand_a, operator, \
trim_scale(operand_b)::text AS operand_b, trim_scale(result)::text AS result, \
to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS created_at \
FROM calculations WHERE calculation_id = $1::text::uuid \
AND (owner_sub = $2 OR ($3 AND status IN ('done', 'error')))";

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
            eprintln!("PostgreSQL-Verbindung fehlgeschlagen: {err}");
            HistoryError::new("Die Datenbank ist derzeit nicht erreichbar.".to_string())
        })?;
        let mut query = String::from(LATEST_QUERY);
        append_trace(&mut query, traceparent);
        let rows = client.query(query.as_str(), &[]).await.map_err(|err| {
            eprintln!("PostgreSQL-Verlauf konnte nicht gelesen werden: {err}");
            HistoryError::new("Der Verlauf konnte nicht gelesen werden.".to_string())
        })?;
        Ok(entries(&rows))
    }

    async fn latest_for(
        &self,
        owner: &HistoryOwner,
        traceparent: Option<&TraceParent>,
    ) -> Result<Vec<HistoryEntry>, HistoryError> {
        let client = self.pool.get().await.map_err(|err| {
            eprintln!("PostgreSQL-Verbindung fehlgeschlagen: {err}");
            HistoryError::new("Die Datenbank ist derzeit nicht erreichbar.".to_string())
        })?;
        let rows = if owner.is_admin {
            let mut query = String::from(HISTORY_ADMIN_QUERY);
            append_trace(&mut query, traceparent);
            client.query(query.as_str(), &[&owner.sub]).await
        } else {
            let mut query = String::from(HISTORY_USER_QUERY);
            append_trace(&mut query, traceparent);
            client.query(query.as_str(), &[&owner.sub]).await
        }
        .map_err(|err| {
            eprintln!("PostgreSQL-Verlauf konnte nicht gelesen werden: {err}");
            HistoryError::new("Der Verlauf konnte nicht gelesen werden.".to_string())
        })?;
        Ok(entries(&rows))
    }

    async fn find_result(
        &self,
        calculation_id: &str,
        owner: &HistoryOwner,
    ) -> Result<Option<HistoryEntry>, HistoryError> {
        let client = self.pool.get().await.map_err(|err| {
            eprintln!("PostgreSQL-Verbindung fehlgeschlagen: {err}");
            HistoryError::new("Die Datenbank ist derzeit nicht erreichbar.".to_string())
        })?;
        let rows = client
            .query(
                RESULT_QUERY,
                &[&calculation_id, &owner.sub, &owner.is_admin],
            )
            .await
            .map_err(|err| {
                eprintln!("PostgreSQL-Einzelabruf konnte nicht gelesen werden: {err}");
                HistoryError::new("Der Einzelabruf konnte nicht gelesen werden.".to_string())
            })?;
        Ok(entries(&rows).into_iter().next())
    }
}

/// Haengt den `traceparent` als SQLCommenter-Kommentar an, falls vorhanden.
fn append_trace(query: &mut String, traceparent: Option<&TraceParent>) {
    if let Some(traceparent) = traceparent {
        query.push(' ');
        query.push_str(&sqlcommenter_comment(traceparent));
    }
}

/// Bildet Zeilen in derselben Spaltenreihenfolge auf Verlaufseintraege ab.
fn entries(rows: &[tokio_postgres::Row]) -> Vec<HistoryEntry> {
    rows.iter()
        .map(|row| HistoryEntry {
            calculation_id: row.get(0),
            operand_a: row.get(1),
            operator: row.get(2),
            operand_b: row.get(3),
            result: row.get(4),
            created_at: row.get(5),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_query_filters_by_owner_and_limits_ten() {
        assert!(HISTORY_USER_QUERY.contains("owner_sub = $1"));
        assert!(HISTORY_USER_QUERY.contains("ORDER BY created_at DESC, id DESC"));
        assert!(HISTORY_USER_QUERY.contains("LIMIT 10"));
        assert!(!HISTORY_USER_QUERY.contains("LIMIT 30"));
    }

    #[test]
    fn admin_query_is_per_owner_union_capped_at_thirty() {
        assert!(HISTORY_ADMIN_QUERY.contains("PARTITION BY owner_sub"));
        assert!(HISTORY_ADMIN_QUERY.contains("rn <= 10"));
        assert!(HISTORY_ADMIN_QUERY.contains("LIMIT 30"));

        // Das Cap auf 10 je Nutzer greift erst nach dem Ranking, im aeusseren
        // SELECT; die Unterabfrage heisst `ranked`.
        let ranked = HISTORY_ADMIN_QUERY
            .find(") AS ranked")
            .expect("Unterabfrage ranked fehlt");
        let cap = HISTORY_ADMIN_QUERY
            .find("WHERE rn <= 10")
            .expect("Cap rn <= 10 fehlt");
        assert!(cap > ranked, "rn <= 10 muss ausserhalb des Rankings stehen");
    }

    #[test]
    fn admin_query_hides_foreign_timeout_rows_but_keeps_own() {
        assert!(HISTORY_ADMIN_QUERY.contains("owner_sub = $1"));
        assert!(HISTORY_ADMIN_QUERY.contains("status <> 'timeout'"));

        // Die Sichtbarkeit wird im inneren SELECT vor dem Ranking gefiltert:
        // sonst belegen fremde timeout-Eintraege Plaetze und verdraengen
        // lesbare Eintraege.
        let ranked = HISTORY_ADMIN_QUERY
            .find(") AS ranked")
            .expect("Unterabfrage ranked fehlt");
        let filter = HISTORY_ADMIN_QUERY
            .find("WHERE owner_sub = $1 OR status <> 'timeout'")
            .expect("Sichtbarkeitsfilter fehlt in der Unterabfrage");
        assert!(
            filter < ranked,
            "Sichtbarkeitsfilter muss vor dem Ranking stehen"
        );
        assert!(
            !HISTORY_ADMIN_QUERY.contains("rn <= 10 AND"),
            "Sichtbarkeitsfilter darf nicht mit dem Cap verknuepft sein"
        );
    }

    #[test]
    fn result_query_enforces_owner_and_admin_status_rules() {
        assert!(RESULT_QUERY.contains("calculation_id = $1::text::uuid"));
        assert!(RESULT_QUERY.contains("owner_sub = $2"));
        assert!(RESULT_QUERY.contains("$3 AND status IN ('done', 'error')"));
        assert!(!RESULT_QUERY.contains("timeout"));
    }
}
