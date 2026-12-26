//! TASK-48: OTLP-Exporter erneuert den Collector-Token über einen
//! Token-Provider statt eines einmalig gesetzten statischen Bearer-Werts.
//!
//! Der SDK-Exporter lebt stundenlang, Workload-Tokens aber nur etwa 60 s.
//! Geprüft wird die Cache-/Ablaufslogik an der Modulgrenze von
//! `calc_core::otlp`:
//!
//! - der Token wird erst bei Bedarf geholt (lazy) und bis zum Ablauf
//!   wiederverwendet,
//! - kurz vor Ablauf (`refresh_skew`) wird ein neuer Token geholt,
//! - ein abgelaufener Token wird nie wiederverwendet, auch wenn die
//!   Erneuerung scheitert.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use calc_core::otlp::{BearerToken, CachedTokenProvider, TokenSource};

/// Fester Startzeitpunkt aller Fälle, damit die Tests deterministisch sind.
fn t0() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000)
}

fn token(value: &str, valid_for: Duration) -> Result<BearerToken, String> {
    Ok(BearerToken::new(value, t0() + valid_for))
}

/// Quelle, die vorbereitete Antworten in Reihenfolge liefert und jeden
/// Abruf zählt. Ein `Err` belegt eine gescheiterte Erneuerung.
struct ScriptedSource {
    calls: Arc<AtomicUsize>,
    answers: Mutex<VecDeque<Result<BearerToken, String>>>,
}

impl ScriptedSource {
    fn new(answers: Vec<Result<BearerToken, String>>) -> (Self, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        (
            Self {
                calls: Arc::clone(&calls),
                answers: Mutex::new(answers.into()),
            },
            calls,
        )
    }
}

impl TokenSource for ScriptedSource {
    fn fetch(&self) -> Result<BearerToken, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.answers
            .lock()
            .expect("Antworten nicht vergiftet")
            .pop_front()
            .unwrap_or_else(|| Err("keine Antwort mehr".to_string()))
    }
}

#[test]
fn token_is_fetched_lazily_and_reused_until_expiry() {
    let (source, calls) = ScriptedSource::new(vec![
        token("token-eins", Duration::from_secs(60)),
        token("token-zwei", Duration::from_secs(120)),
    ]);
    let provider = CachedTokenProvider::with_refresh_skew(source, Duration::ZERO);

    // Lazy: der Aufbau des Providers holt noch nichts.
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "Provider holt den Token erst bei Bedarf"
    );

    let start = t0();
    assert_eq!(provider.bearer_at(start).as_deref(), Some("token-eins"));
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    // Kurz vor Ablauf dient der gecachte Token weiter.
    assert_eq!(
        provider
            .bearer_at(start + Duration::from_secs(59))
            .as_deref(),
        Some("token-eins")
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "gültiger Token wird gecacht statt je Export neu geholt"
    );

    // Ab dem Ablaufzeitpunkt ist der alte Token tot: der nächste Export
    // nutzt einen anderen, frisch geholten Token.
    assert_eq!(
        provider
            .bearer_at(start + Duration::from_secs(60))
            .as_deref(),
        Some("token-zwei")
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[test]
fn token_is_renewed_before_expiry_with_refresh_skew() {
    let (source, calls) = ScriptedSource::new(vec![
        token("token-eins", Duration::from_secs(60)),
        token("token-zwei", Duration::from_secs(120)),
    ]);
    let provider = CachedTokenProvider::with_refresh_skew(source, Duration::from_secs(30));

    let start = t0();
    assert_eq!(provider.bearer_at(start).as_deref(), Some("token-eins"));
    assert_eq!(
        provider
            .bearer_at(start + Duration::from_secs(29))
            .as_deref(),
        Some("token-eins")
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    // 30 s vor Ablauf wird erneuert, nicht erst danach.
    assert_eq!(
        provider
            .bearer_at(start + Duration::from_secs(30))
            .as_deref(),
        Some("token-zwei")
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[test]
fn expired_token_is_never_reused_when_refresh_fails() {
    let (source, _calls) = ScriptedSource::new(vec![
        token("token-eins", Duration::from_secs(60)),
        Err("IdP nicht erreichbar".to_string()),
    ]);
    let provider = CachedTokenProvider::with_refresh_skew(source, Duration::ZERO);

    assert_eq!(provider.bearer_at(t0()).as_deref(), Some("token-eins"));

    // Nach Ablauf keine stille Wiederverwendung: der Collector würde den
    // alten Token mit 401 verwerfen. Lieber kein Bearer als ein abgelaufener.
    assert_eq!(
        provider.bearer_at(t0() + Duration::from_secs(60)),
        None,
        "abgelaufener Token darf nie wiederverwendet werden"
    );
    assert_eq!(
        provider.bearer_at(t0() + Duration::from_secs(61)),
        None,
        "auch ein späterer Export fällt nicht auf den toten Token zurück"
    );
}
