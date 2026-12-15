//! Redis-Adapter des Backends (`calc_backend::adapters::redis_publisher`).
//!
//! `RedisPublisher` veröffentlicht Ergebnisse und Fehlerereignisse als
//! Redis-Streams. Geschrieben wird `XADD <key> MAXLEN 1 *` (exakte, nicht
//! approximative Länge) gefolgt von `EXPIRE <key> 60` in einer nicht-
//! transaktionalen Pipeline (docs/SPECS.md §5). Die Felder stammen aus den
//! Stream-Feldverträgen `result_stream_fields`/`error_stream_fields`.
//!
//! Jede Publikation nutzt eine frische Verbindung aus der konfigurierten
//! Redis-URL; redis-rs authentifiziert sie anhand der URL. Eine langlebige
//! Verbindung könnte nach einem Redis-Neustart dauerhaft abgerissen bleiben.
//! Ein fehlgeschlagener Versuch wird einmal mit einer weiteren frischen
//! Verbindung wiederholt; der Stream behält `MAXLEN 1`, ein Wiederholen
//! erzeugt also keinen doppelten Eintrag.

use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use redis::aio::MultiplexedConnection;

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
}

impl RedisPublisher {
    /// Erzeugt einen Publisher aus der Redis-URL.
    pub fn new(redis_url: &str) -> Result<Self, PublishError> {
        let client = redis::Client::open(redis_url)
            .map_err(|err| PublishError::new(format!("Ungültige Redis-URL: {err}")))?;
        Ok(Self { client })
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

    /// Schreibt `XADD` + `EXPIRE` als nicht-transaktionale Pipeline.
    ///
    /// Jeder Versuch nutzt eine frische Verbindung. Der letzte Fehler wird
    /// nach erschöpften Versuchen unverändert gemeldet.
    async fn xadd(&self, key: &str, fields: &[(String, String)]) -> Result<(), PublishError> {
        let mut last_error = None;
        for _ in 0..PUBLISH_ATTEMPTS {
            match self.try_xadd(key, fields).await {
                Ok(()) => return Ok(()),
                Err(err) => last_error = Some(err),
            }
        }
        Err(last_error.unwrap_or_else(|| {
            PublishError::new("Redis-Publikation ohne Versuch ist nicht möglich.".to_string())
        }))
    }

    /// Ein Publikationsversuch über eine frische Verbindung.
    async fn try_xadd(&self, key: &str, fields: &[(String, String)]) -> Result<(), PublishError> {
        let mut conn = self.connect().await?;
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
        .arg("1")
        .arg("*")
        .arg(fields);
    pipe.cmd("EXPIRE").arg(key).arg(60);
    pipe
}

#[async_trait]
impl ResultPublisher for RedisPublisher {
    async fn publish_result(&self, entry: &PublishedResult) -> Result<(), PublishError> {
        let key = result_key(&entry.calculation_id);
        let fields = result_stream_fields(entry);
        self.xadd(&key, &fields).await
    }

    async fn publish_error(
        &self,
        calculation_id: &str,
        traceparent: Option<&str>,
    ) -> Result<(), PublishError> {
        let key = result_key(calculation_id);
        let fields = error_stream_fields(calculation_id, traceparent);
        self.xadd(&key, &fields).await
    }
}

/// Stream-Key eines Auftrags (`calc:result:<calculation_id>`, SPECS §5).
fn result_key(calculation_id: &str) -> String {
    format!("calc:result:{calculation_id}")
}
