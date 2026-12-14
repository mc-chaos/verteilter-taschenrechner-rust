# services/db/migrations/

Versionierte SQL-Migrationen fuer PostgreSQL. Sie ersetzen das fruehere
Tabellenschema aus `../01-init.sh`; `01-init.sh` legt nur noch die
`pg_otel`-Extension und die Monitoring-Rolle an.

## Konventionen

- **Format:** `V<nummer>__<snake_case_name>.sql` (refinery-Standard),
  aufsteigend und lueckenlos. Eine bereits ausgelieferte Migration wird nie
  umnummeriert oder inhaltlich geaendert; Korrekturen kommen als neue Datei.
- **Idempotenz:** Wo es ohne Datenverlust geht, `IF NOT EXISTS` bzw.
  Existenzpruefungen. Migrationen werden trotzdem nur einmal ausgefuehrt;
  Idempotenz schuetzt bestehende Volumes, wenn eine Datei manuell erneut
  geprueft wird.
- **Keine Secrets:** Kein Passwort, Token oder Sub-Wert im SQL. Werte, die
  zur Laufzeit noetig sind, liest die Migration aus einem GUC der
  Migrationsverbindung (siehe `V2`).
- **Reihenfolge:** aufsteigende Nummer, abhaengigkeitsgetrieben:
  1. Spalten und Status-Constraint (`V1`),
  2. Alt-Daten-Zuordnung und `NOT NULL` (`V2`),
  3. Indizes (`V3`).

## Runner-Anschluss

Die Migrationen laufen im einmaligen Compose-Dienst `migrate`
(Backend-Image, Subkommando `migrate`) mit `refinery` ueber
`tokio-postgres` als **Migrator-Rolle** (`DB_MIGRATOR_USER`), nicht als
Anwendungsrolle (ADR-002 Entscheidung 8, `docs/fine-concept-auth.md`
Abschnitt 2.6). Der Compose-Dienst mountet dieses Verzeichnis
schreibgeschuetzt nach `/migrations` und setzt `MIGRATIONS_DIR=/migrations`;
der Build-Kontext ist die Repository-Wurzel, ein Einbetten beim Build ist
gleichwertig. Der Runner:

- liest die Dateien in aufsteigender Versionsnummer,
- fuehrt jede Datei in einer eigenen Transaktion aus,
- merkt sich die angewandte Version in seiner History-Tabelle,
- setzt fuer `V2` bei Bedarf `app.admin_sub` (z. B. per
  `PGOPTIONS='-c app.admin_sub=<sub>'` oder `SET app.admin_sub = ...`
  vor dem Lauf),
- bricht bei Fehlern ab (`ON_ERROR_STOP`-Semantik) und startet nicht neu.

Die Rollen und ihre Rechte legt `../roles/roles.sql` an; es laeuft vor den
Migrationen (siehe `../roles/README.md`).
