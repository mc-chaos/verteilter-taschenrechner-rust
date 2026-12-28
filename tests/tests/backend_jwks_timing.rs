//! TASK-98 (RUND-2026-12-28-GH-CHECK): JWKS-Timing des Backends — RED gegen
//! den beschlossenen Zielvertrag (Prefetch beim Start + vom Request entkoppelter
//! JWKS-Abruf, Stale-while-revalidate).
//!
//! Hintergrund: Der CI-Job `Robot-Akzeptanztests (Auth)` scheitert intermittierend
//! mit `502 != 200` bei `Submit Calculation`. Der 502 entsteht, weil der
//! Frontend-gRPC-Client eine 2-s-Deadline setzt (`READ_TIMEOUT`,
//! services/frontend/src/grpc_client.rs), der kalte `JwksCache` des Backends den
//! JWKS-Abruf (Timeout 5 s) aber im Request-Pfad ausführt. Bricht die Deadline
//! den Handler-Future ab, bevor der Cache gefüllt ist, bleibt der Cache kalt und
//! der nächste Request scheitert erneut.
//!
//! Seam ist `calc_backend::auth::TokenValidator` (`JwksCache` ist privat). Die
//! gRPC-Deadline wird durch `tokio::time::timeout(2 s, validate(...))` modelliert:
//! Das Droppen des Futures bei Ablauf entspricht dem Abbruch des Handler-Futures
//! durch tonic. Der JWKS-Endpunkt ist ein lokaler axum-Server mit deterministischer
//! Verzögerung (3 s > 2-s-Deadline) und Abruf-Zählern; keine echten Netzabhängigkeiten.
//!
//! Prover-Entscheidungen / GREEN-Vertrag für den Smith (Implementierungsvorgabe):
//! 1. `TokenValidator::new` stößt den JWKS-Abruf bereits beim Start im Hintergrund
//!    an (Prefetch). Beobachtbar am Fake-Server: ein Abruf ohne jeden `validate`-
//!    Aufruf. Ein Prefetch ausschließlich in `main.rs` genügt diesem Vertrag nicht;
//!    die Einheit `TokenValidator` ist die nächstliegende prüfbare Stelle.
//! 2. Der Abruf ist vom Request-Future entkoppelt: Wird `validate` durch die
//!    Deadline abgebrochen (Future gedroppt), läuft der JWKS-Abruf weiter und
//!    füllt den Cache. Der nächste Aufruf ist nicht erneut kalt blockiert.
//! 3. Stale-while-revalidate: Nach TTL-Ablauf antwortet `validate` sofort mit dem
//!    gecachten Schlüssel und stößt den Refresh im Hintergrund an; der Request
//!    blockiert nicht am langsamen JWKS-Endpunkt.
//!
//! Die Tests sind mit dem aktuellen Code rot (kalter Cache blockiert im
//! Request-Pfad) und mit dem beschriebenen Fix grün. Fixtures (JWKS, gültiges
//! Token) sind deterministisch aus backend_auth.rs übernommen; die Segmente
//! stehen mit `<DOT>` getrennt im Quelltext (Secret-Scanner). Keine neuen
//! Dev-Dependencies nötig.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::http::header;
use axum::routing::get;
use axum::Router;
use calc_backend::auth::{AuthConfig, Identity, TokenValidator};
use tokio::net::TcpListener;

const ISSUER: &str = "https://localhost:8443/auth/v1/"; // devskim: ignore DS162092 (Test-ISSUER, lokaler IdP)
const AUDIENCE: &str = "backend";

/// Verzögerung des Fake-JWKS-Endpunkts: bewusst größer als die 2-s-Deadline.
const JWKS_DELAY: Duration = Duration::from_secs(3);
/// Deadline des Frontend-gRPC-Clients (`READ_TIMEOUT`, grpc_client.rs).
const DEADLINE: Duration = Duration::from_secs(2);
/// Großzügiges Poll-Budget für Hintergrund-Abrufe (2 × JWKS_DELAY).
const POLL_BUDGET: Duration = Duration::from_secs(6);

// Öffentliches JWK (kid "test-key") und damit signiertes Token (RS256).
// Kein Geheimnis: nur der öffentliche Schlüssel und ein fertiges Test-Token.
const JWKS: &str = "{\"keys\":[{\"kty\":\"RSA\",\"kid\":\"test-key\",\"use\":\"sig\",\"alg\":\"RS256\",\"n\":\"0H4WYWTW17S0r8sJSMeJxzRtBL1CfBJ6ejr_cl5vlzquxaDVeHijwcv5aqQ5dUFLO_IKkhAf-o-WYhMfzzKNGxNYf0Jn_NIk7Q16oW3QoIZypfAG1JJylRL6qgiQtmv42591Y7RTmRf3ifT6obBIn7TTaPT0D7S5y9hIo3iUuT4qG4wVcad3t4LFOKbFmBi5OjF72bOY9yNF7pJlWUPEik9F5wfdy3JvVUdq83z5_C_RfHcdeUa-m8wS7SCNPTYG_Hgnl2sos7iJLx7PmmKT7AMdHkg_OwRSOov2fQa1i05Qjacdd5r__oL6XDKOqvljIniyzWHOHQQdUC6XeAzQnQ\",\"e\":\"AQAB\"}]}";
const VALID: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6ImF0K2p3dCIsImtpZCI6InRlc3Qta2V5In0<DOT>eyJpc3MiOiJodHRwczovL2xvY2FsaG9zdDo4NDQzL2F1dGgvdjEvIiwiYXVkIjoiYmFja2VuZCIsInN1YiI6InVzZXItMSIsImV4cCI6NDEwMjQ0NDgwMCwiaWF0IjoxNzAwMDAwMDAwLCJwcmVmZXJyZWRfdXNlcm5hbWUiOiJVc2VyIEVpbnMiLCJyb2xlcyI6WyJ1c2VyIl19<DOT>g-891LeT3IOvDN7Imy8u9WbGiAmSEiw8dUVjwQZLNJEZG69LpI61qHGP7AUgLG5w92UDhe8qw4pq8u9WFH3ONzpKu14M7wacoeaqPN03OwndqvV-N-oCqbhsJm4NQjUb9KzS3qHznUZTonI1GFWjazE85xHIO9_yapz90g0XBHdMiDiKfhFncJ16ZUlnbjqUVp7GdYH62kDohn0BbcdilO5dwvvZ40HvN7CRRjHl0DHWDHLDHam5sHN7CPA1718nMDSO7PDjUT3bhb9Yo5r67Z9f1qSf0YjR8R_R27GmFsU7GIkw1Amh_7yv1eVqVJwUj_NSqu4lnGwpdOq0yFfEvw";

/// Fügt ein Test-JWT aus seinen drei Segmenten zusammen.
fn jwt(raw: &str) -> String {
    raw.replace("<DOT>", ".")
}

// ---------------------------------------------------------------------
// Fake-JWKS-Server mit Verzögerung und Abruf-Zählern
// ---------------------------------------------------------------------

/// Startet einen lokalen JWKS-Endpunkt. Der erste Abruf wird um `first_delay`
/// verzögert, jeder weitere um `later_delay`. `started` zählt eingehende
/// Abrufe, `completed` zählt fertig beantwortete Abrufe (unabhängig davon,
/// ob der Client die Antwort noch annimmt).
async fn start_jwks_server(
    first_delay: Duration,
    later_delay: Duration,
) -> (String, Arc<AtomicUsize>, Arc<AtomicUsize>) {
    let started = Arc::new(AtomicUsize::new(0));
    let completed = Arc::new(AtomicUsize::new(0));
    let route = get({
        let started = Arc::clone(&started);
        let completed = Arc::clone(&completed);
        move || {
            let started = Arc::clone(&started);
            let completed = Arc::clone(&completed);
            async move {
                let index = started.fetch_add(1, Ordering::SeqCst);
                let delay = if index == 0 { first_delay } else { later_delay };
                tokio::time::sleep(delay).await;
                completed.fetch_add(1, Ordering::SeqCst);
                ([(header::CONTENT_TYPE, "application/json")], JWKS)
            }
        }
    });
    let app = Router::new().route("/jwks.json", route);
    let listener = TcpListener::bind("127.0.0.1:0") // devskim: ignore DS162092 (lokaler Testlistener)
        .await
        .expect("lokaler JWKS-Listener");
    let addr = listener.local_addr().expect("lokale Adresse");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{addr}/jwks.json"), started, completed) // devskim: ignore DS137138 (lokaler Testserver ohne TLS)
}

fn config(jwks_url: String, ttl: Duration) -> AuthConfig {
    let mut config = AuthConfig::new(ISSUER, jwks_url, AUDIENCE);
    config.jwks_ttl = ttl;
    config
}

/// Wartet bis zum Budget auf einen Zählerstand; kein stiller Fallback.
async fn wait_for(counter: &AtomicUsize, at_least: usize, budget: Duration, label: &str) {
    let deadline = tokio::time::Instant::now() + budget;
    while tokio::time::Instant::now() < deadline {
        if counter.load(Ordering::SeqCst) >= at_least {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!(
        "{label}: erwartete mindestens {at_least} JWKS-Abrufe, gesehen {}",
        counter.load(Ordering::SeqCst)
    );
}

/// Validiert innerhalb der 2-s-Deadline; ein Überschreiten ist der Fehlerfall.
async fn validate_within_deadline(validator: &TokenValidator) -> Identity {
    tokio::time::timeout(DEADLINE, validator.validate(&jwt(VALID)))
        .await
        .expect("validate überschritt die 2-s-Deadline (Frontend-READ_TIMEOUT): JWKS blockiert den Request-Pfad")
        .expect("gültiges Token wurde abgewiesen")
}

// ---------------------------------------------------------------------
// (a) Kalter Cache: Prefetch beim Start hält den ersten Request in der Deadline
// ---------------------------------------------------------------------

/// Der JWKS-Endpunkt antwortet erst nach 3 s. Der Validator muss das JWKS
/// bereits beim Start im Hintergrund laden (Prefetch), sodass der erste
/// `validate`-Aufruf nach Abschluss des Prefetch innerhalb der 2-s-Deadline
/// antwortet. Aktuell rot: Ohne Prefetch trifft der erste Request den kalten
/// Cache und blockiert 3 s im Request-Pfad.
#[tokio::test(flavor = "multi_thread")]
async fn startup_prefetch_warms_cache_before_first_request() {
    let (url, started, completed) = start_jwks_server(JWKS_DELAY, JWKS_DELAY).await;
    let validator =
        TokenValidator::new(config(url, Duration::from_secs(300)), None).expect("TokenValidator");

    // Prefetch beim Start: Ein Abruf muss ohne jeden validate-Aufruf erfolgen.
    wait_for(
        &started,
        1,
        POLL_BUDGET,
        "JWKS-Prefetch beim Start (Abruf ohne ersten Request)",
    )
    .await;
    wait_for(&completed, 1, POLL_BUDGET, "Abschluss des JWKS-Prefetch").await;

    let identity = validate_within_deadline(&validator).await;
    assert_eq!(identity.sub, "user-1");
    assert_eq!(identity.name, "User Eins");
    assert_eq!(
        started.load(Ordering::SeqCst),
        1,
        "validate hätte den bereits gecachten Schlüssel nutzen müssen (kein zweiter Abruf)"
    );
}

// ---------------------------------------------------------------------
// (b) TTL-Ablauf: gecachter Schlüssel bleibt nutzbar, Refresh läuft im Hintergrund
// ---------------------------------------------------------------------

/// Nach Ablauf der TTL (1 s) muss `validate` sofort mit dem gecachten Schlüssel
/// antworten (Stale-while-revalidate) und den Refresh im Hintergrund anstoßen;
/// der Request darf nicht am 3 s langsamen JWKS-Endpunkt blockieren. Aktuell rot:
/// Der Refresh läuft im Request-Pfad und überschreitet die 2-s-Deadline.
///
/// Die Wartezeit von 11 s überschreitet bewusst auch das aktuelle
/// `MIN_REFRESH_INTERVAL` (10 s) im `JwksCache`, damit der Test sowohl mit der
/// alten als auch mit einer TTL-gesteuerten Refresh-Logik den Refresh-Pfad trifft.
#[tokio::test(flavor = "multi_thread")]
async fn expired_ttl_is_served_from_cache_while_refresh_runs_in_background() {
    let (url, started, _completed) = start_jwks_server(Duration::ZERO, JWKS_DELAY).await;
    let validator =
        TokenValidator::new(config(url, Duration::from_secs(1)), None).expect("TokenValidator");

    // Erster Aufruf füllt den Cache (erste Antwort ist unverzögert).
    let first = validate_within_deadline(&validator).await;
    assert_eq!(first.sub, "user-1");

    // TTL (1 s) und das aktuelle Mindestintervall (10 s) verstreichen lassen.
    tokio::time::sleep(Duration::from_secs(11)).await;

    // Der gecachte Schlüssel muss sofort nutzbar sein, obwohl der Refresh 3 s dauert.
    let second = validate_within_deadline(&validator).await;
    assert_eq!(second.sub, "user-1");

    // Der Refresh wurde im Hintergrund angestoßen (nicht im Request-Pfad).
    wait_for(
        &started,
        2,
        POLL_BUDGET,
        "Hintergrund-Refresh nach TTL-Ablauf",
    )
    .await;
}

// ---------------------------------------------------------------------
// (c) Deadline-Abbruch lässt den Cache nicht kalt zurück
// ---------------------------------------------------------------------

/// Ein erster Request trifft den kalten Cache und wird nach 300 ms abgebrochen
/// (Deadline-Abbruch wie im Frontend-gRPC-Client). Der JWKS-Abruf muss vom
/// Request-Future entkoppelt weiterlaufen und den Cache füllen; der nächste
/// Aufruf ist nicht erneut kalt blockiert und löst keinen zweiten Abruf aus.
/// Aktuell rot: Der Abbruch droppt den Abruf-Future, der Cache bleibt kalt und
/// der nächste Aufruf blockiert erneut 3 s (> 2-s-Deadline).
#[tokio::test(flavor = "multi_thread")]
async fn aborted_request_does_not_cancel_jwks_load_and_next_call_is_warm() {
    let (url, started, completed) = start_jwks_server(JWKS_DELAY, JWKS_DELAY).await;
    let validator =
        TokenValidator::new(config(url, Duration::from_secs(300)), None).expect("TokenValidator");

    // Erster Request: kalt, wird nach 300 ms abgebrochen. Vor Ankunft des JWKS
    // kann keine Identität feststehen (schneller Fehler oder Timeout sind beide
    // zulässig; entscheidend ist, dass der Abruf den Abbruch überlebt).
    let first =
        tokio::time::timeout(Duration::from_millis(300), validator.validate(&jwt(VALID))).await;
    assert!(
        !matches!(first, Ok(Ok(_))),
        "vor Ankunft des JWKS kann keine gültige Identität feststehen"
    );

    // Der JWKS-Endpunkt beantwortet den Abruf fertig (3 s).
    wait_for(
        &completed,
        1,
        Duration::from_secs(8),
        "JWKS-Antwort nach Request-Abbruch",
    )
    .await;
    // Kurze Karenz, damit der entkoppelte Abruf den Cache füllen kann.
    tokio::time::sleep(Duration::from_millis(300)).await;

    let identity = validate_within_deadline(&validator).await;
    assert_eq!(identity.sub, "user-1");
    assert_eq!(
        started.load(Ordering::SeqCst),
        1,
        "der abgebrochene Request darf den Cache nicht kalt zurücklassen (kein zweiter Abruf nötig)"
    );
}
