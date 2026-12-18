//! TASK-82: `RedisPublisher` soll die Redis-Verbindung wiederverwenden
//! statt sie bei jeder Publikation neu aufzubauen.
//!
//! Beobachtet wird das an der Schnittstelle: Ein Test-Doppelgaenger auf
//! `127.0.0.1` spricht das noetige RESP und zaehlt die angenommenen
//! TCP-Verbindungen. Eine Wiederverwendung bedeutet, dass zwei
//! aufeinanderfolgende Publikationen ueber genau eine Verbindung laufen.
//!
//! AC1 (Messung): die Zahl der Verbindungsaufbauten ist der Messwert.
//! AC2 (Reconnect): nach einem abgerissenen Verbindungsversuch baut der
//! Publisher genau einmal neu auf und die naechste Publikation gelingt
//! erneut ueber die neue Verbindung.

use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use calc_backend::adapters::RedisPublisher;
use calc_backend::ports::{PublishedResult, ResultPublisher};

/// Zustand und Verhalten des Test-Doppelgaengers.
struct ServerState {
    /// Anzahl angenommener TCP-Verbindungen (der Messwert fuer AC1).
    accepts: AtomicUsize,
    /// Anzahl gelesener `XADD`-Befehle.
    xadds: AtomicUsize,
    /// Beim wievielten `XADD` (prozessweit) die Verbindung ohne Antwort
    /// geschlossen wird; `None` schliesst nie.
    close_on_xadd: Option<usize>,
    shutdown: AtomicBool,
}

/// Minimaler Redis-Ersatz: beantwortet den Verbindungsaufbau von redis-rs
/// (`CLIENT SETINFO`), `PING`, `XADD` und `EXPIRE` und zaehlt Verbindungen.
struct FakeRedis {
    addr: SocketAddr,
    state: Arc<ServerState>,
    accept_thread: Option<JoinHandle<()>>,
}

impl FakeRedis {
    fn start(close_on_xadd: Option<usize>) -> Self {
        let listener =
            TcpListener::bind("127.0.0.1:0").expect("Test-Doppelgaenger muss binden koennen");
        let addr = listener
            .local_addr()
            .expect("gebundene Adresse muss lesbar sein");
        let state = Arc::new(ServerState {
            accepts: AtomicUsize::new(0),
            xadds: AtomicUsize::new(0),
            close_on_xadd,
            shutdown: AtomicBool::new(false),
        });
        let thread_state = Arc::clone(&state);
        let accept_thread = thread::spawn(move || {
            for stream in listener.incoming() {
                if thread_state.shutdown.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = stream else { break };
                thread_state.accepts.fetch_add(1, Ordering::SeqCst);
                let connection_state = Arc::clone(&thread_state);
                thread::spawn(move || handle_connection(stream, connection_state));
            }
        });
        Self {
            addr,
            state,
            accept_thread: Some(accept_thread),
        }
    }

    fn url(&self) -> String {
        format!("redis://{}", self.addr)
    }

    fn accepts(&self) -> usize {
        self.state.accepts.load(Ordering::SeqCst)
    }
}

impl Drop for FakeRedis {
    fn drop(&mut self) {
        self.state.shutdown.store(true, Ordering::SeqCst);
        // Weckt den blockierenden accept, damit der Thread sauber endet.
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.accept_thread.take() {
            let _ = handle.join();
        }
    }
}

fn handle_connection(stream: TcpStream, state: Arc<ServerState>) {
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);
    while let Some(args) = read_command(&mut reader) {
        let Some(name) = args.first() else { continue };
        let name = name.to_ascii_uppercase();
        let reply: Vec<u8> = match name.as_str() {
            "PING" => b"+PONG\r\n".to_vec(),
            "XADD" => {
                let number = state.xadds.fetch_add(1, Ordering::SeqCst) + 1;
                if state.close_on_xadd == Some(number) {
                    // Verbindung ohne Antwort schliessen: der Client sieht
                    // einen abgerissenen Verbindungsversuch.
                    let _ = writer.shutdown(Shutdown::Both);
                    return;
                }
                b"$15\r\n1700000000000-0\r\n".to_vec()
            }
            "EXPIRE" => b":1\r\n".to_vec(),
            _ => b"+OK\r\n".to_vec(),
        };
        if writer.write_all(&reply).is_err() {
            return;
        }
    }
}

/// Liest einen RESP-Befehl als Argumentliste.
fn read_command(reader: &mut impl BufRead) -> Option<Vec<String>> {
    let mut line = String::new();
    if reader.read_line(&mut line).ok()? == 0 {
        return None;
    }
    let line = line.trim_end();
    let count: usize = line.strip_prefix('*')?.parse().ok()?;
    let mut args = Vec::with_capacity(count);
    for _ in 0..count {
        let mut header = String::new();
        reader.read_line(&mut header).ok()?;
        let len: usize = header.trim_end().strip_prefix('$')?.parse().ok()?;
        let mut buf = vec![0u8; len + 2];
        reader.read_exact(&mut buf).ok()?;
        buf.truncate(len);
        args.push(String::from_utf8_lossy(&buf).into_owned());
    }
    Some(args)
}

fn published_result(id: &str) -> PublishedResult {
    PublishedResult {
        calculation_id: id.to_string(),
        operand_a: "0.1".to_string(),
        operator: "+".to_string(),
        operand_b: "0.2".to_string(),
        result: "0.3".to_string(),
        created_at: "2026-12-18T12:00:00Z".to_string(),
        traceparent: None,
    }
}

async fn publish(publisher: &RedisPublisher, id: &str) -> Result<(), String> {
    let entry = published_result(id);
    tokio::time::timeout(Duration::from_secs(10), publisher.publish_result(&entry))
        .await
        .map_err(|_| "Publish haengt (Timeout nach 10 s)".to_string())?
        .map_err(|err| err.to_string())
}

/// AC1: Zwei aufeinanderfolgende Publikationen teilen sich eine Verbindung.
/// Bei einem Aufbau je Publish waeren es zwei angenommene Verbindungen.
#[tokio::test]
async fn zwei_publish_aufrufe_teilen_eine_verbindung() {
    let redis = FakeRedis::start(None);
    let publisher = RedisPublisher::new(&redis.url()).expect("Publisher muss erzeugbar sein");

    publish(&publisher, "123e4567-e89b-12d3-a456-426614174000")
        .await
        .expect("erste Publikation muss gelingen");
    publish(&publisher, "123e4567-e89b-12d3-a456-426614174001")
        .await
        .expect("zweite Publikation muss gelingen");

    assert_eq!(
        redis.accepts(),
        1,
        "zwei Publikationen muessen ueber eine wiederverwendete Verbindung laufen, \
         nicht ueber einen Neuaufbau je Publish"
    );
    assert_eq!(
        redis.state.xadds.load(Ordering::SeqCst),
        2,
        "beide Publikationen muessen als XADD beim Server ankommen"
    );
}

/// AC2: Reisst die Verbindung waehrend einer Publikation ab, baut der
/// Publisher genau einmal neu auf; die naechste Publikation nutzt die neue
/// Verbindung weiter. Bei einem Neuaufbau je Publish waeren es vier
/// Verbindungen statt zwei.
#[tokio::test]
async fn nach_verbindungsabbruch_reconnectet_der_publisher_genau_einmal() {
    // Der zweite XADD prozessweit wird ohne Antwort quittiert: die erste
    // Publikation gelingt, die naechste trifft eine abgerissene Verbindung.
    let redis = FakeRedis::start(Some(2));
    let publisher = RedisPublisher::new(&redis.url()).expect("Publisher muss erzeugbar sein");

    publish(&publisher, "123e4567-e89b-12d3-a456-426614174000")
        .await
        .expect("erste Publikation muss gelingen");

    // Diese Publikation scheitert zuerst, der Publisher muss genau einmal
    // neu verbinden und dann erfolgreich schreiben.
    publish(&publisher, "123e4567-e89b-12d3-a456-426614174001")
        .await
        .expect("Publikation muss nach genau einem Reconnect gelingen");
    assert_eq!(
        redis.accepts(),
        2,
        "nach dem Abbruch muss genau ein Reconnect stattfinden \
         (eine abgerissene plus eine neue Verbindung)"
    );

    // Die neue Verbindung bleibt gueltig: kein weiterer Aufbau.
    publish(&publisher, "123e4567-e89b-12d3-a456-426614174002")
        .await
        .expect("dritte Publikation muss ueber die bestehende Verbindung gelingen");
    assert_eq!(
        redis.accepts(),
        2,
        "nach erfolgreichem Reconnect darf kein weiterer Verbindungsaufbau folgen"
    );
}
