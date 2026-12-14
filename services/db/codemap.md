# services/db/

## Responsibility

PostgreSQL-16.6-Datenbank des Taschenrechners samt pg_otel-Extension für
Observability. Das Verzeichnis baut das Image (`Containerfile`), legt die
Basis an (`01-init.sh`: pg_otel, Monitorrolle) und besitzt die versionierten
Migrationen (`migrations/`), die DB-Rollen (`roles/`) und die
Referenzabfragen (`queries/`). Es enthält keinen Anwendungscode;
Backend und Frontend nutzen die Datenbank.

## Design

- **Gepinntes Basis-Image:** `postgres:16.6-bookworm` per Digest, im
  Builder- und im Laufzeit-Stage derselbe Digest.
- **pg_otel aus gepinntem Commit:** `PG_OTEL_COMMIT` (cbandy/pg_otel),
  `PGRX_VERSION=0.19.3`, `RUST_VERSION=1.96.0`, `RUSTUP_VERSION=1.27.1`.
  Der rustup-Installer wird gegen eine feste SHA256-Prüfsumme geprüft.
- **Multi-Stage:** Der Builder kompiliert mit `cargo pgrx package`; das
  Laufzeit-Image übernimmt nur `.so`, `.control` und die SQL-Skripte nach
  `/usr/lib/postgresql/16/lib` bzw. `.../extension`. Keine Rust- oder
  Build-Toolchain im Laufzeit-Image.
- **Init nur beim ersten Start:** `01-init.sh` liegt per Bind-Mount in
  `/docker-entrypoint-initdb.d` und läuft auf leerem Datenverzeichnis.
- **Idempotenz:** Anweisungen mit `IF NOT EXISTS` bzw. Existenzprüfung
  über `\gexec`; `ON_ERROR_STOP=1` bricht bei Fehlern ab.
- **Migrationen (M11):** `migrations/V1__calculations_owner_status.sql`
  (owner_sub, owner_name, status done|error|timeout), `V2__backfill_legacy_owner.sql`
  (Alt-Einträge an `admin`, bricht ohne `app.admin_sub` ab),
  `V3__history_indexes.sql`. Der Dienst `migrate` (`calc-backend migrate`)
  wendet sie geordnet und protokolliert in `schema_migrations` an.
- **Rollen und Abfragen (M11):** `roles/roles.sql` legt migrator,
  frontend_app und backend_app mit minimalen Rechten an; `queries/`
  enthält die Referenzabfragen für per-User-Historie, Admin-Union und
  Retention.

## Flow

`01-init.sh` liest `POSTGRES_USER`, `POSTGRES_DB`, `OTEL_MONITOR_USER` und
`OTEL_MONITOR_PASSWORD` aus der Umgebung und bricht bei fehlenden Werten ab.
Dann verbindet es sich per Socket als Superuser und führt einen
psql-Block aus:

1. `CREATE EXTENSION IF NOT EXISTS pg_otel` (in `public`).
2. Tabelle `calculations`: `id BIGSERIAL` als Primärschlüssel,
   `calculation_id UUID UNIQUE`, `operand_a`/`operand_b NUMERIC(24,10)`,
   `operator` mit CHECK auf `+ - * /`, `result NUMERIC(36,10)`,
   `created_at TIMESTAMPTZ DEFAULT NOW()`, CHECK gegen Division durch 0.
3. Index `idx_calculations_created_at_desc` auf
   `(created_at DESC, id DESC)` für den Verlauf.
4. Monitoring-Rolle `OTEL_MONITOR_USER`: `CREATE ROLE ... LOGIN` nur wenn
   sie fehlt, `GRANT pg_monitor`, danach ein idempotentes
   `ALTER ROLE ... PASSWORD`. Das Passwort kommt per `\getenv` aus
   `PGPASSWORD`, nicht aus der Prozessliste.

Trigger oder `NOTIFY` enthält das Skript nicht.

## Integration

- **Backend (`postgres_store`):** schreibt Rechnungen per `INSERT INTO
  calculations (...)` in die Tabelle.
- **Frontend (`db_reader`):** liest die zehn neuesten Einträge mit
  `FROM calculations ORDER BY created_at DESC, id DESC LIMIT 10`.
- **Verbindung:** beide Services erreichen `db:5432` über `core_net`,
  `database_url` ist `postgres://...@db:5432/${POSTGRES_DB}`.
- **Zugangsdaten:** aus `config/env-template` (`POSTGRES_USER`,
  `POSTGRES_PASSWORD`, `POSTGRES_DB`, `OTEL_MONITOR_USER`,
  `OTEL_MONITOR_PASSWORD`), lokal überschrieben in
  `config/local-secrets.conf`; `podman-compose.yml` reicht sie als
  Umgebung durch und pinnt `POSTGRES_HOST_AUTH_METHOD=scram-sha-256`.
- **Observability:** `pg_otel` exportiert Traces und Logs an
  `http://otel-collector:4318`; der Collector verbindet sich als
  Monitoring-Rolle.
- **Persistenz:** benanntes Volume `calc_pgdata` auf
  `/var/lib/postgresql/data`.
- **Healthcheck:** `pg_isready -U $POSTGRES_USER -d $POSTGRES_DB`.
