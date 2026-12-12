//! Echte Infrastruktur-Adapter des Backends (`calc_backend::adapters`).
//!
//! `PostgresStore` persistiert Berechnungen über `deadpool-postgres` und
//! `tokio-postgres`; `RedisPublisher` veröffentlicht Ergebnisse und
//! Fehlerereignisse als Redis-Streams über die asynchrone `redis`-API.

pub mod postgres_store;
pub mod redis_publisher;

pub use postgres_store::PostgresStore;
pub use redis_publisher::RedisPublisher;
