//! TASK-6 (M5 Services) / TASK-88: noch nicht abgedeckte Randfälle der
//! Frontend-Service-Verträge.
//!
//! Vertrag: docs/SPECS.md §3 (OTLP-Gateway: 413 mit wörtlicher Meldung für
//! jede Payload über 262144 Byte) und AGENTS.md („keine stillen Fallbacks":
//! das OTLP-TCP-Relay meldet Connect-Fehler über sein Result).
//!
//! Die SOAP-Wire-Prüfungen dieses Files (202-Annahme mit Echo der
//! calculation_id, SOAPAction in Anführungszeichen, Nicht-202-Antworten,
//! Fault-Übernahme) sind mit TASK-88 auf den gRPC-Vertrag umgezogen:
//! frontend_grpc_client.rs prüft Echo/Status-Abweichung, Fehlerabbildung
//! und Timeouts gegen einen echten gRPC-Server. Die REST-Vertragsprüfungen
//! bleiben unverändert.
//!
//! Beide verbleibenden Tests laufen gegen die echte Schnittstelle: der
//! axum-Router über `tower::oneshot` bzw. das echte Relay gegen einen
//! lokalen TCP-Port. Es gibt keine Netzabhängigkeit.

use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Request};
use axum::response::Response;
use calc_frontend::api::{router, AppState};
use calc_frontend::otel::{run_grpc_relay, OtelGateway};
use calc_frontend::ports::{ForwardError, OtelForwarder, Signal};
use http_body_util::BodyExt;
use tower::ServiceExt;

const OTLP_LIMIT_BYTES: usize = 262144;
const OTLP_LIMIT_DETAIL: &str = "OTLP-Payload überschreitet das Limit von 262144 Bytes.";

async fn body_string(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Forwarder ohne Wirkung: Der Gateway-Test prüft nur das Größenlimit vor
/// dem Weiterleiten.
struct NoopForwarder;

#[async_trait]
impl OtelForwarder for NoopForwarder {
    async fn forward(
        &self,
        _signal: Signal,
        _content_type: &str,
        _body: &[u8],
    ) -> Result<u16, ForwardError> {
        Ok(200)
    }
}

fn otel_state() -> AppState {
    AppState {
        backend_client: None,
        result_reader: None,
        history_reader: None,
        health: None,
        otel: Some(Arc::new(OtelGateway::new(Arc::new(NoopForwarder)))),
    }
}

/// §3: Jede Payload über 262144 Byte liefert 413 mit der wörtlichen Meldung –
/// auch dann, wenn sie das Framework-Standardlimit von 2 MiB überschreitet.
/// Die Grenze selbst ist bereits durch
/// `otel_gateway_enforces_256_kib_limit_with_verbatim_message` abgedeckt;
/// hier geht es um die Größen oberhalb des axum-Defaults.
#[tokio::test(flavor = "multi_thread")]
async fn otel_gateway_rejects_payload_above_framework_default_with_verbatim_detail() {
    let request = Request::builder()
        .method("POST")
        .uri("/otel/v1/traces")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(vec![b'x'; 2 * 1024 * 1024 + 1]))
        .unwrap();

    let response = router(otel_state()).oneshot(request).await.unwrap();

    assert_eq!(
        response.status().as_u16(),
        413,
        "Payload über {OTLP_LIMIT_BYTES} Byte muss 413 liefern"
    );
    assert_eq!(
        body_string(response).await,
        format!("{{\"detail\":\"{OTLP_LIMIT_DETAIL}\"}}"),
        "413 muss die wörtliche OTLP-Limit-Meldung tragen"
    );
}

// ---------------------------------------------------------------------
// Devil-Gate: gRPC-Relay meldet unerreichbaren Upstream (AGENTS.md)
// ---------------------------------------------------------------------

/// AGENTS.md („keine stillen Fallbacks") und SPECS §3 (Gateway): Ein
/// Connect-Fehler zum Collector darf nicht still verworfen werden. Der
/// Relay meldet ihn über sein `Result`; `main.rs` loggt ein `Err`.
///
/// Der Bind-Port wird über eine kurzlebige Probe ermittelt; die Race ist für
/// diesen Einzelprozess-Test vernachlässigbar.
#[tokio::test(flavor = "multi_thread")]
async fn grpc_relay_reports_unreachable_upstream() {
    let probe = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bind = probe.local_addr().unwrap();
    drop(probe);

    // Upstream-Adresse reservieren und freigeben: dort lauscht niemand.
    let upstream_probe = TcpListener::bind("127.0.0.1:0").unwrap();
    let upstream = upstream_probe.local_addr().unwrap();
    drop(upstream_probe);

    let bind_arg = bind.to_string();
    let upstream_arg = upstream.to_string();
    let relay = tokio::spawn(async move { run_grpc_relay(&bind_arg, &upstream_arg).await });

    // Warten, bis der Relay lauscht, und die Client-Verbindung offen halten.
    let mut client = None;
    for _ in 0..200 {
        match tokio::net::TcpStream::connect(bind).await {
            Ok(stream) => {
                client = Some(stream);
                break;
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(10)).await,
        }
    }
    let _client = client.expect("Relay muss auf dem Bind-Port lauschen");

    match tokio::time::timeout(Duration::from_secs(5), relay).await {
        Err(_) => panic!(
            "run_grpc_relay hat den Connect-Fehler still verworfen: kein Err innerhalb von 5 s"
        ),
        Ok(Err(join)) => panic!("Relay-Task ist abgestürzt: {join}"),
        Ok(Ok(Ok(()))) => {
            panic!("run_grpc_relay darf den Connect-Fehler nicht als Erfolg melden")
        }
        Ok(Ok(Err(err))) => {
            assert!(
                !err.to_string().is_empty(),
                "IO-Fehler muss eine Meldung tragen"
            );
        }
    }
}
