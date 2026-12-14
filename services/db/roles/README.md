# services/db/roles/

Rollen-SQL fuer PostgreSQL. `roles.sql` legt die Anwendungsrollen an und
setzt die minimalen `GRANT`s; es enthaelt keine Secrets.

## Rollen

| Rolle | Recht | Empfaenger |
|---|---|---|
| `DB_MIGRATOR_USER` | DDL, Owner der Tabellen, `CREATE` im Schema | Migrationsdienst `migrate` |
| `DB_FRONTEND_USER` | nur `SELECT` | Frontend/BFF (Historie, Einzelabruf) |
| `DB_BACKEND_USER` | `SELECT`, `INSERT`, `UPDATE`, `DELETE`, Sequenz | Backend (Schreiben, Retention) |
| `OTEL_MONITOR_USER` | nur lesend, `pg_monitor` | OTel-Collector (`../01-init.sh`) |

Die Rollen sind keine OIDC-Clients (ADR-002 Entscheidung 5). Passwoerter
stehen nur in `config/local-secrets.conf` und kommen beim Aufruf aus der
Umgebung.

## Aufruf

`roles.sql` laeuft als Superuser (`POSTGRES_USER`) gegen die
Anwendungsdatenbank. Es ist idempotent und laeuft **vor** den Migrationen
(`../migrations/`): Auf einem bestehenden Volume uebernimmt die
Migrator-Rolle den Besitz der alten Tabelle, auf einem frischen Volume
existieren die Default-Privileges schon, wenn die Migrationen die Tabelle
anlegen.

Das Aufrufmuster steht im Kopf von `roles.sql`; `psql` liest die Datei per
Standardeingabe, die Passwoerter kommen per `-e` aus der Umgebung.

## Einbindung in den Stack

`podman-compose.yml` mountet dieses Verzeichnis nach `/roles` und
`../02-roles.sh` als Init-Hook `/docker-entrypoint-initdb.d/02-roles.sh` des
`db`-Dienstes. Der Hook laeuft alphabetisch nach `01-init.sh` und vor dem
gesunden `db`-Healthcheck, auf den der einmalige `migrate`-Dienst wartet.
Die `DB_*`-Werte kommen aus `config/local-secrets.conf`.

**Bestehendes Volume:** Init-Hooks laufen nur auf einem leeren
Datenverzeichnis. Fehlen die Rollen auf einem alten `calc_pgdata`, schlaegt
`migrate` mit einer klaren Fehlermeldung fehl (kein stiller Fallback). Abhilfe
ohne Datenverlust: `roles.sql` einmal manuell im `db`-Container ausfuehren
(Aufrufmuster oben).
