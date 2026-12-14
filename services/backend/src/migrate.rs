//! Einmaliger SQL-Migrationslauf (`calc_backend::migrate`).
//!
//! Das Subkommando `calc-backend migrate` liest die Migrationen aus
//! `MIGRATIONS_DIR` (Format `V<nummer>__<name>.sql`), sortiert sie numerisch
//! und führt jede Datei in einer eigenen Transaktion gegen die konfigurierte
//! Datenbank aus. Angewendete Migrationen werden in `schema_migrations`
//! (Version, Dateiname, Checksumme) festgehalten, damit ein zweiter Lauf
//! idempotent ist und nachträglich geänderte Dateien auffallen.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use tokio_postgres::NoTls;

/// Standardverzeichnis der Migrationen in der Repository-Struktur.
pub const DEFAULT_MIGRATIONS_DIR: &str = "services/db/migrations";

/// History-Tabelle des Runners.
const MIGRATIONS_TABLE: &str = "schema_migrations";

/// Fester Schlüssel für den Advisory-Lock, der parallele Läufe serialisiert.
const ADVISORY_LOCK_KEY: i64 = 0x006d_6967_7261_7465;

/// Fehler beim Migrationslauf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrateError {
    message: String,
}

impl MigrateError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for MigrateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for MigrateError {}

/// Eine gefundene Migrationsdatei.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Migration {
    /// Numerische Version aus dem Dateinamen (`V<n>__...`).
    pub version: u32,
    /// Dateiname ohne Verzeichnis.
    pub file_name: String,
    /// Vollständiger Pfad.
    pub path: PathBuf,
    /// SQL-Inhalt der Datei.
    pub sql: String,
    /// Stabile Checksumme des Inhalts (FNV-1a, 64 Bit, hex).
    pub checksum: String,
}

/// Parst die Version aus einem Migrationsdateinamen `V<n>__<name>.sql`.
///
/// Ein Name ohne `V`-Präfix, ohne `__`, mit nicht-numerischer oder Null-Version
/// oder ohne `.sql`-Endung wird mit einer deutschen Meldung abgelehnt.
pub fn parse_migration_file_name(file_name: &str) -> Result<u32, MigrateError> {
    let rest = file_name
        .strip_prefix('V')
        .ok_or_else(|| invalid_name(file_name, "der Name muss mit 'V' beginnen"))?;
    let (version, remainder) = rest
        .split_once("__")
        .ok_or_else(|| invalid_name(file_name, "nach der Version fehlt die Trennung '__'"))?;
    let version: u32 = version.parse().map_err(|_| {
        invalid_name(
            file_name,
            "die Version zwischen 'V' und '__' muss eine ganze Zahl sein",
        )
    })?;
    if version == 0 {
        return Err(invalid_name(
            file_name,
            "die Version muss größer als 0 sein",
        ));
    }
    let name = remainder
        .strip_suffix(".sql")
        .ok_or_else(|| invalid_name(file_name, "der Name muss auf '.sql' enden"))?;
    if name.is_empty() {
        return Err(invalid_name(
            file_name,
            "der Name zwischen '__' und '.sql' fehlt",
        ));
    }
    Ok(version)
}

fn invalid_name(file_name: &str, reason: &str) -> MigrateError {
    MigrateError::new(format!(
        "Ungültiger Migrationsdateiname {file_name:?}: {reason}. Erwartet wird V<nummer>__<name>.sql."
    ))
}

/// Stabile 64-Bit-Checksumme (FNV-1a) des Dateiinhalts als Hex-String.
pub fn checksum(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Liest alle `*.sql`-Dateien aus `dir`, sortiert sie numerisch und lehnt
/// doppelte Versionen ab. Andere Dateien (z. B. `README.md`) werden ignoriert.
pub fn discover_migrations(dir: &Path) -> Result<Vec<Migration>, MigrateError> {
    let entries = fs::read_dir(dir).map_err(|err| {
        MigrateError::new(format!(
            "Migrationsverzeichnis {} ist nicht lesbar: {err}",
            dir.display()
        ))
    })?;

    let mut migrations = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| {
            MigrateError::new(format!(
                "Eintrag in {} ist nicht lesbar: {err}",
                dir.display()
            ))
        })?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                MigrateError::new(format!(
                    "Dateiname {} ist kein gültiges UTF-8",
                    path.display()
                ))
            })?
            .to_string();
        if !file_name.ends_with(".sql") {
            continue;
        }
        let version = parse_migration_file_name(&file_name)?;
        let bytes = fs::read(&path).map_err(|err| {
            MigrateError::new(format!(
                "Migration {} ist nicht lesbar: {err}",
                path.display()
            ))
        })?;
        let sql = String::from_utf8(bytes.clone()).map_err(|_| {
            MigrateError::new(format!(
                "Migration {} ist kein gültiges UTF-8",
                path.display()
            ))
        })?;
        migrations.push(Migration {
            version,
            file_name,
            path,
            sql,
            checksum: checksum(&bytes),
        });
    }

    if migrations.is_empty() {
        return Err(MigrateError::new(format!(
            "Migrationsverzeichnis {} enthält keine .sql-Dateien",
            dir.display()
        )));
    }
    sort_and_check(&mut migrations)?;
    Ok(migrations)
}

/// Sortiert numerisch (nicht lexikografisch) und lehnt doppelte Versionen ab.
fn sort_and_check(migrations: &mut [Migration]) -> Result<(), MigrateError> {
    migrations.sort_by_key(|migration| migration.version);
    for pair in migrations.windows(2) {
        if pair[0].version == pair[1].version {
            return Err(MigrateError::new(format!(
                "Doppelte Migrationsversion V{}: {} und {}",
                pair[0].version, pair[0].file_name, pair[1].file_name
            )));
        }
    }
    Ok(())
}

/// Liest `app.admin_sub` aus `PGOPTIONS` (`-c app.admin_sub=<sub>` oder
/// `-capp.admin_sub=<sub>`) für `V2`. `tokio-postgres` wertet libpq-Optionen
/// nicht selbst aus, deshalb setzt der Runner den Wert explizit.
pub fn admin_sub_from_pgoptions(pgoptions: &str) -> Option<String> {
    let mut tokens = pgoptions.split_whitespace();
    while let Some(token) = tokens.next() {
        let candidate = if token == "-c" {
            tokens.next()
        } else {
            token.strip_prefix("-c")
        };
        if let Some(value) = candidate.and_then(|option| option.strip_prefix("app.admin_sub=")) {
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

/// Meldet Lücken in der Versionsfolge, bricht aber nicht ab.
fn warn_gaps(migrations: &[Migration]) {
    for pair in migrations.windows(2) {
        if pair[1].version != pair[0].version + 1 {
            eprintln!(
                "Warnung: Lücke zwischen V{} ({}) und V{} ({}).",
                pair[0].version, pair[0].file_name, pair[1].version, pair[1].file_name
            );
        }
    }
}

/// Führt alle Migrationen aus `migrations_dir` gegen `database_url` aus.
pub async fn run(database_url: &str, migrations_dir: &Path) -> Result<(), MigrateError> {
    let migrations = discover_migrations(migrations_dir)?;
    warn_gaps(&migrations);

    let (mut client, connection) =
        tokio_postgres::connect(database_url, NoTls)
            .await
            .map_err(|err| {
                MigrateError::new(format!("Verbindung zur Datenbank fehlgeschlagen: {err}"))
            })?;
    let connection_task = tokio::spawn(async move {
        if let Err(err) = connection.await {
            eprintln!("Datenbankverbindung beendet: {err}");
        }
    });

    let result = apply_all(&mut client, &migrations).await;
    drop(client);
    let _ = connection_task.await;
    result
}

async fn apply_all(
    client: &mut tokio_postgres::Client,
    migrations: &[Migration],
) -> Result<(), MigrateError> {
    client
        .batch_execute(&format!(
            "CREATE TABLE IF NOT EXISTS {MIGRATIONS_TABLE} (\
                 version BIGINT PRIMARY KEY, \
                 file_name TEXT NOT NULL UNIQUE, \
                 checksum TEXT NOT NULL, \
                 applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()\
             )"
        ))
        .await
        .map_err(|err| {
            MigrateError::new(format!(
                "History-Tabelle {MIGRATIONS_TABLE} konnte nicht angelegt werden: {err}"
            ))
        })?;

    client
        .execute("SELECT pg_advisory_lock($1)", &[&ADVISORY_LOCK_KEY])
        .await
        .map_err(|err| {
            MigrateError::new(format!("Advisory-Lock konnte nicht erworben werden: {err}"))
        })?;

    if let Some(admin_sub) =
        admin_sub_from_pgoptions(&std::env::var("PGOPTIONS").unwrap_or_default())
    {
        client
            .query_one(
                "SELECT set_config('app.admin_sub', $1, false)",
                &[&admin_sub],
            )
            .await
            .map_err(|err| {
                MigrateError::new(format!("app.admin_sub konnte nicht gesetzt werden: {err}"))
            })?;
    }

    let rows = client
        .query(
            &format!(
                "SELECT version, file_name, checksum FROM {MIGRATIONS_TABLE} ORDER BY version"
            ),
            &[],
        )
        .await
        .map_err(|err| {
            MigrateError::new(format!(
                "Angewendete Migrationen konnten nicht gelesen werden: {err}"
            ))
        })?;

    let mut applied: BTreeMap<u32, (String, String)> = BTreeMap::new();
    for row in rows {
        let version: i64 = row.get(0);
        let version = u32::try_from(version).map_err(|_| {
            MigrateError::new(format!(
                "Die Datenbank enthält eine ungültige Migrationsversion {version}"
            ))
        })?;
        applied.insert(version, (row.get(1), row.get(2)));
    }
    let highest_applied = applied.keys().next_back().copied();

    for migration in migrations {
        match applied.remove(&migration.version) {
            Some((file_name, checksum)) => {
                if file_name != migration.file_name {
                    return Err(MigrateError::new(format!(
                        "V{} ist in der Datenbank als {file_name:?} vermerkt, im Verzeichnis heißt sie {:?}. Eine ausgelieferte Migration wird nie umbenannt.",
                        migration.version, migration.file_name
                    )));
                }
                if checksum != migration.checksum {
                    return Err(MigrateError::new(format!(
                        "Migration {} wurde nach dem Anwenden geändert (Checksumme {checksum} statt {}). Korrekturen gehören in eine neue Datei.",
                        migration.file_name, migration.checksum
                    )));
                }
                println!(
                    "Migration {} ist bereits angewendet, übersprungen.",
                    migration.file_name
                );
            }
            None => {
                if let Some(highest) = highest_applied {
                    if migration.version < highest {
                        return Err(MigrateError::new(format!(
                            "Migration {} (V{}) ist älter als die bereits angewendete V{highest}; die Reihenfolge ist ungültig.",
                            migration.file_name, migration.version
                        )));
                    }
                }
                apply_one(client, migration).await?;
            }
        }
    }

    if let Some((version, (file_name, _))) = applied.into_iter().next() {
        return Err(MigrateError::new(format!(
            "Die Datenbank kennt Migration V{version} ({file_name}), aber die Datei fehlt im Migrationsverzeichnis."
        )));
    }

    Ok(())
}

async fn apply_one(
    client: &mut tokio_postgres::Client,
    migration: &Migration,
) -> Result<(), MigrateError> {
    let tx = client.transaction().await.map_err(|err| {
        MigrateError::new(format!(
            "Transaktion für {} konnte nicht gestartet werden: {err}",
            migration.file_name
        ))
    })?;
    tx.batch_execute(&migration.sql).await.map_err(|err| {
        MigrateError::new(format!(
            "Migration {} ist fehlgeschlagen: {err}",
            migration.file_name
        ))
    })?;
    tx.execute(
        &format!(
            "INSERT INTO {MIGRATIONS_TABLE} (version, file_name, checksum) VALUES ($1, $2, $3)"
        ),
        &[
            &i64::from(migration.version),
            &migration.file_name,
            &migration.checksum,
        ],
    )
    .await
    .map_err(|err| {
        MigrateError::new(format!(
            "Migration {} konnte nicht protokolliert werden: {err}",
            migration.file_name
        ))
    })?;
    tx.commit().await.map_err(|err| {
        MigrateError::new(format!(
            "Commit von {} fehlgeschlagen: {err}",
            migration.file_name
        ))
    })?;
    println!("Migration {} angewendet.", migration.file_name);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_migration(version: u32, file_name: &str) -> Migration {
        Migration {
            version,
            file_name: file_name.to_string(),
            path: PathBuf::new(),
            sql: String::new(),
            checksum: String::new(),
        }
    }

    #[test]
    fn parses_valid_file_names() {
        assert_eq!(parse_migration_file_name("V1__init.sql").unwrap(), 1);
        assert_eq!(parse_migration_file_name("V10__add_index.sql").unwrap(), 10);
        assert_eq!(
            parse_migration_file_name("V3__history_indexes.sql").unwrap(),
            3
        );
    }

    #[test]
    fn rejects_invalid_file_names() {
        for name in [
            "init.sql",
            "1__init.sql",
            "V__init.sql",
            "Vabc__init.sql",
            "V0__init.sql",
            "V1init.sql",
            "V1__.sql",
            "V1__init.txt",
        ] {
            assert!(
                parse_migration_file_name(name).is_err(),
                "{name} hätte abgelehnt werden müssen"
            );
        }
    }

    #[test]
    fn sorts_numerically_not_lexicographically() {
        let mut migrations = vec![
            test_migration(10, "V10__ten.sql"),
            test_migration(2, "V2__two.sql"),
            test_migration(1, "V1__one.sql"),
        ];
        sort_and_check(&mut migrations).unwrap();
        let versions: Vec<u32> = migrations.iter().map(|m| m.version).collect();
        assert_eq!(versions, vec![1, 2, 10]);
    }

    #[test]
    fn rejects_duplicate_versions() {
        let mut migrations = vec![
            test_migration(1, "V1__a.sql"),
            test_migration(1, "V1__b.sql"),
        ];
        let err = sort_and_check(&mut migrations).unwrap_err();
        assert!(err.to_string().contains("Doppelte Migrationsversion V1"));
    }

    #[test]
    fn reads_admin_sub_from_pgoptions() {
        assert_eq!(
            admin_sub_from_pgoptions("-c app.admin_sub=abc"),
            Some("abc".to_string())
        );
        assert_eq!(
            admin_sub_from_pgoptions("-capp.admin_sub=abc"),
            Some("abc".to_string())
        );
        assert_eq!(admin_sub_from_pgoptions("-c app.admin_sub="), None);
        assert_eq!(admin_sub_from_pgoptions("-c search_path=public"), None);
        assert_eq!(admin_sub_from_pgoptions(""), None);
    }

    #[test]
    fn checksum_is_stable_and_content_sensitive() {
        assert_eq!(checksum(b"SELECT 1;"), checksum(b"SELECT 1;"));
        assert_ne!(checksum(b"SELECT 1;"), checksum(b"SELECT 2;"));
        assert_eq!(checksum(b"").len(), 16);
    }
}
