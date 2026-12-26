//! Redis-Adapter des Backends (`calc_backend::adapters::redis_publisher`).
//!
//! `RedisPublisher` veröffentlicht Ergebnisse und Fehlerereignisse als
//! Redis-Streams. Geschrieben wird `XADD <key> MAXLEN 1 *` (exakte, nicht
//! approximative Länge) gefolgt von `EXPIRE <key> 60` in einer nicht-
//! transaktionalen Pipeline (docs/SPECS.md §5). Die Felder stammen aus den
//! Stream-Feldverträgen `result_stream_fields`/`error_stream_fields`.
//!
//! Die Verbindung zur konfigurierten Redis-URL wird im Publisher gehalten
//! und über Publikationen hinweg wiederverwendet; redis-rs authentifiziert
//! sie anhand der URL. Reisst sie während einer Publikation ab, wird sie
//! verworfen, genau einmal neu aufgebaut und die Publikation erneut
//! versucht. Der Stream behält `MAXLEN 1`, ein Wiederholen erzeugt also
//! keinen doppelten Eintrag.

use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use calc_core::redis_stream::{stream_key, STREAM_MAXLEN, STREAM_TTL_SECONDS};
use redis::aio::MultiplexedConnection;
use tokio::sync::Mutex;

use crate::ports::{
    error_stream_fields, result_stream_fields, PublishError, PublishedResult, ResultPublisher,
};

/// Anzahl der Publikationsversuche je Stream-Eintrag.
const PUBLISH_ATTEMPTS: usize = 2;

/// Sorgt dafür, dass der Verbindungsaufbau nur einmal pro Prozess geloggt
/// wird (kein Log-Spam, keine Zugangsdaten).
static CONNECTION_LOGGED: AtomicBool = AtomicBool::new(false);

/// Veröffentlicht Ergebnisse und Fehlerereignisse als Redis-Streams.
pub struct RedisPublisher {
    client: redis::Client,
    /// Wiederverwendete Verbindung; nach einem Abbruch wieder `None`.
    connection: Mutex<Option<MultiplexedConnection>>,
}

impl RedisPublisher {
    /// Erzeugt einen Publisher aus der Redis-URL.
    pub fn new(redis_url: &str) -> Result<Self, PublishError> {
        let client = redis::Client::open(redis_url)
            .map_err(|err| PublishError::new(format!("Ungültige Redis-URL: {err}")))?;
        Ok(Self {
            client,
            connection: Mutex::new(None),
        })
    }

    /// Baut eine frische Verbindung auf, authentifiziert sie explizit und
    /// prüft sie mit `PING`.
    ///
    /// Der erste Aufbau im Prozess wird einmalig geloggt: Ziel aus der
    /// Verbindungsinformation, nur ob Userinfo/Passwort vorhanden sind
    /// (nie deren Wert) und die Ergebnisse von Verbindungsaufbau, `AUTH`
    /// und `PING`.
    async fn connect(&self) -> Result<MultiplexedConnection, PublishError> {
        let (addr, username, password) = {
            let info = self.client.get_connection_info();
            let redis = info.redis_settings();
            (
                info.addr().to_string(),
                redis.username().map(str::to_string),
                redis.password().map(str::to_string),
            )
        };
        let userinfo = userinfo_presence(username.as_deref(), password.as_deref());

        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|err| {
                let message = format!("Redis-Verbindung fehlgeschlagen: {}", error_context(&err));
                log_connection_once(&format!(
                    "Redis-Verbindungsaufbau zu {addr}: {userinfo}; \
                     get_multiplexed_async_connection fehlgeschlagen: {message}"
                ));
                PublishError::new(message)
            })?;

        let auth = match password {
            Some(password) => {
                let mut auth = redis::cmd("AUTH");
                if let Some(username) = username {
                    auth.arg(username);
                }
                auth.arg(password);
                auth.query_async::<()>(&mut conn).await.map_err(|err| {
                    let message = format!(
                        "Redis-Authentifizierung fehlgeschlagen: {}",
                        error_context(&err)
                    );
                    log_connection_once(&format!(
                        "Redis-Verbindungsaufbau zu {addr}: {userinfo}; {message}"
                    ));
                    PublishError::new(message)
                })?;
                "AUTH erfolgreich"
            }
            None => "keine Authentifizierung konfiguriert",
        };

        redis::cmd("PING")
            .query_async::<String>(&mut conn)
            .await
            .map_err(|err| {
                let message = format!("Redis-PING fehlgeschlagen: {}", error_context(&err));
                log_connection_once(&format!(
                    "Redis-Verbindungsaufbau zu {addr}: {userinfo}; {auth}; {message}"
                ));
                PublishError::new(message)
            })?;

        log_connection_once(&format!(
            "Redis-Verbindungsaufbau zu {addr}: {userinfo}; \
             get_multiplexed_async_connection erfolgreich; {auth}; PING erfolgreich."
        ));
        Ok(conn)
    }

    /// Liefert die wiederverwendete Verbindung oder baut genau eine auf.
    ///
    /// Der Mutex hält den Aufbau zusammen: parallele Publikationen teilen
    /// sich dieselbe Verbindung.
    async fn connection(&self) -> Result<MultiplexedConnection, PublishError> {
        let mut cached = self.connection.lock().await;
        if let Some(conn) = cached.as_ref() {
            return Ok(conn.clone());
        }
        let conn = self.connect().await?;
        *cached = Some(conn.clone());
        Ok(conn)
    }

    /// Verwirft die zwischengespeicherte Verbindung nach einem Abbruch,
    /// damit der nächste Versuch genau einmal neu aufbaut.
    async fn discard_connection(&self) {
        *self.connection.lock().await = None;
    }

    /// Schreibt `XADD` + `EXPIRE` als nicht-transaktionale Pipeline.
    ///
    /// Ein fehlgeschlagener Versuch verwirft die Verbindung und wiederholt
    /// die Publikation nach genau einem Neuaufbau. Der letzte Fehler wird
    /// nach erschöpften Versuchen unverändert gemeldet.
    async fn xadd(&self, key: &str, fields: &[(String, String)]) -> Result<(), PublishError> {
        let mut last_error = None;
        for _ in 0..PUBLISH_ATTEMPTS {
            match self.try_xadd(key, fields).await {
                Ok(()) => return Ok(()),
                Err(err) => {
                    self.discard_connection().await;
                    last_error = Some(err);
                }
            }
        }
        Err(last_error.unwrap_or_else(|| {
            PublishError::new("Redis-Publikation ohne Versuch ist nicht möglich.".to_string())
        }))
    }

    /// Ein Publikationsversuch über die wiederverwendete Verbindung.
    async fn try_xadd(&self, key: &str, fields: &[(String, String)]) -> Result<(), PublishError> {
        let mut conn = self.connection().await?;
        xadd_pipeline(key, fields)
            .query_async::<()>(&mut conn)
            .await
            .map_err(|err| {
                PublishError::new(format!(
                    "Redis-Pipeline fehlgeschlagen: {}",
                    error_context(&err)
                ))
            })
    }
}

/// Schreibt genau eine Verbindungs-Debugzeile pro Prozess.
fn log_connection_once(message: &str) {
    if !CONNECTION_LOGGED.swap(true, Ordering::Relaxed) {
        eprintln!("{message}");
    }
}

/// Beschreibt, ob die Verbindungsinformation Benutzername/Passwort enthält.
///
/// Nur die Anwesenheit wird benannt, nie ein Wert.
fn userinfo_presence(username: Option<&str>, password: Option<&str>) -> &'static str {
    match (username, password) {
        (Some(_), Some(_)) => "Userinfo mit Benutzername und Passwort vorhanden",
        (Some(_), None) => "Userinfo mit Benutzername vorhanden",
        (None, Some(_)) => "Userinfo mit Passwort vorhanden",
        (None, None) => "keine Userinfo vorhanden",
    }
}

/// Deutsche Fehlerbeschreibung mit Redis-Fehlerart, Server-Code und
/// Source-Kette. Zugangsdaten enthält sie nicht.
fn error_context(err: &redis::RedisError) -> String {
    let mut text = format!("{err} (Art: {:?}", err.kind());
    if let Some(code) = err.code() {
        text.push_str(&format!(", Code: {code}"));
    }
    text.push(')');
    let mut source = std::error::Error::source(err);
    while let Some(cause) = source {
        text.push_str(&format!("; verursacht durch: {cause}"));
        source = cause.source();
    }
    text
}

/// Baut die Pipeline für einen Stream-Eintrag.
fn xadd_pipeline(key: &str, fields: &[(String, String)]) -> redis::Pipeline {
    let mut pipe = redis::pipe();
    pipe.cmd("XADD")
        .arg(key)
        .arg("MAXLEN")
        .arg(STREAM_MAXLEN)
        .arg("*")
        .arg(fields);
    pipe.cmd("EXPIRE").arg(key).arg(STREAM_TTL_SECONDS);
    pipe
}

#[async_trait]
impl ResultPublisher for RedisPublisher {
    async fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError> {
        let key = stream_key(&entry.calculation_id);
        let fields = result_stream_fields(entry);
        self.xadd(&key, &fields).await
    }

    async fn publish_error(
        &self,
        calculation_id: &str,
        traceparent: Option<&str>,
    ) -> Result<(), PublishError> {
        let key = stream_key(calculation_id);
        let fields = error_stream_fields(calculation_id, traceparent);
        self.xadd(&key, &fields).await
    }
}
