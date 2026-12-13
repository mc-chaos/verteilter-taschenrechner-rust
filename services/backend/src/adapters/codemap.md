# services/backend/src/adapters/

## Responsibility

Konkrete Infrastruktur-Adapter des Backends. Der Ordner implementiert die
Ports aus `../ports.rs` mit echter Technik: `PostgresStore` schreibt
Berechnungen nach PostgreSQL, `RedisPublisher` veröffentlicht Ergebnisse
und Fehler als Redis-Streams. Die Domänen- und Worker-Schicht kennt nur
die Traits, nie diese Typen.

## Design

- Hexagonale Architektur: Ports sind Traits (`CalculationStore`,
  `ResultPublisher`), Adapter sind die austauschbaren Implementierungen.
- `mod.rs` deklariert die Module und re-exportiert beide Typen flach
  (`calc_backend::adapters::{PostgresStore, RedisPublisher}`).
- `PostgresStore` hält einen `deadpool_postgres::Pool` (lazy, `NoTls`)
  und implementiert `CalculationStore` per `async_trait`.
- `RedisPublisher` hält eine `MultiplexedConnection` und implementiert
  `ResultPublisher` per `async_trait`.
- Fehler werden nicht verschluckt, sondern als `StoreError` bzw.
  `PublishError` mit deutscher Meldung zurückgegeben.
- Konstruktoren trennen Aufbau und Nutzung: `new(...)` baut die
  Verbindung, die Traits bedienen den Betrieb.

## Flow

`PostgresStore::insert_with_trace` (und `insert` als Delegation mit
`None`):

1. Verbindung aus dem Pool holen, Transaktion starten.
2. Felder der `ValidatedCalculation` und des `Decimal`-Ergebnisses in
   kanonische Strings wandeln (`operator_symbol` liefert `+ - * /`).
3. `INSERT INTO calculations (...) VALUES ($1::uuid, ...) RETURNING
   to_char(created_at AT TIME ZONE 'UTC', ...)`; optional hängt ein
   SQLCommenter-Kommentar aus dem `traceparent` am SQL.
4. `created_at` lesen, `commit`, dann `StoredCalculation` zurückgeben.
   Erst nach dem Commit wird veröffentlicht („erst Store, dann Publish“).

`RedisPublisher::publish_result` / `publish_error`:

1. Stream-Key `calc:result:<calculation_id>` bilden.
2. Felder über `result_stream_fields` / `error_stream_fields` erzeugen.
3. In `xadd` eine nicht-transaktionale Pipeline schreiben:
   `XADD <key> MAXLEN 1 * <fields>` und `EXPIRE <key> 60`.

## Integration

- `main.rs` baut beide Adapter aus `Config` (`database_url`,
  `redis_url`), legt sie als `Arc` in den `Worker` und bricht bei
  Verbindungsfehlern mit Exit-Code ab.
- Der `Worker` nutzt sie nur über die Port-Traits; `server`/`domain`
  bleiben unabhängig von der konkreten Technik.
- Abhängigkeiten: `deadpool-postgres`, `tokio-postgres`, `redis`,
  `async_trait`; `calc_core` liefert `Decimal` und die OTel-Helfer
  (`sqlcommenter_comment`, `TraceParent`).
- Feldverträge und Stream-Layout folgen `docs/SPECS.md` §5.
