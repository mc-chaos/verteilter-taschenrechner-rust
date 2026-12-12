//! TASK-6 (M5 Services): noch nicht abgedeckte Randfälle der
//! Frontend-Service-Verträge.
//!
//! Vertrag: docs/SPECS.md §3 (OTLP-Gateway: 413 mit wörtlicher Meldung für
//! jede Payload über 262144 Byte) und §4 (das Frontend sendet die SOAPAction
//! in Anführungszeichen; eine erfolgreiche SOAP-Antwort muss genau HTTP 202
//! liefern und die gesendete `calculation_id` bestätigen).
//!
//! Beide Tests laufen gegen die echte Schnittstelle: der axum-Router über
//! `tower::oneshot` bzw. der echte `HttpSoapClient` gegen einen lokalen
//! TCP-SOAP-Server. Es gibt keine Netzabhängigkeit.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Request};
use axum::response::Response;
use calc_core::soap::{
    build_soap_fault, build_submit_response, SoapFaultCode, SubmitCalculationRequest,
};
use calc_frontend::api::{router, AppState};
use calc_frontend::otel::{run_grpc_relay, OtelGateway};
use calc_frontend::ports::{ForwardError, OtelForwarder, Signal, SoapClient, SoapError};
use calc_frontend::soap_client::{HttpSoapClient, SOAP_ACTION};
use http_body_util::BodyExt;
use tower::ServiceExt;

const ENV_NS: &str = "http://schemas.xmlsoap.org/soap/envelope/";
const CALC_NS: &str = "urn:verteilter-taschenrechner:soap:v1";

const SENT_UUID: &str = "123e4567-e89b-12d3-a456-426614174000";
const OTHER_UUID: &str = "123e4567-e89b-12d3-a456-426614174001";
const OTLP_LIMIT_BYTES: usize = 262144;
const OTLP_LIMIT_DETAIL: &str = "OTLP-Payload überschreitet das Limit von 262144 Bytes.";

async fn body_string(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn submit_request() -> SubmitCalculationRequest {
    SubmitCalculationRequest {
        calculation_id: SENT_UUID.to_string(),
        operand_a: "0.1".to_string(),
        operator: "+".to_string(),
        operand_b: "0.2".to_string(),
    }
}

/// Lokaler SOAP-Server, der genau eine Anfrage annimmt, die kopflos
/// gelesenen Request-Header zurückschickt und mit HTTP 202 plus
/// `build_submit_response(response_id)` antwortet.
fn spawn_soap_server(
    response_id: &str,
) -> (String, mpsc::Receiver<String>, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Fake-SOAP-Server muss binden");
    let addr = listener.local_addr().unwrap();
    let (headers_tx, headers_rx) = mpsc::channel::<String>();
    let response_id = response_id.to_string();

    let handle = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().expect("SOAP-Verbindung annehmen");
        let mut received: Vec<u8> = Vec::new();
        let mut buffer = [0u8; 4096];
        while !received.windows(4).any(|window| window == b"\r\n\r\n") {
            match socket.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(n) => received.extend_from_slice(&buffer[..n]),
            }
        }
        headers_tx
            .send(String::from_utf8_lossy(&received).into_owned())
            .ok();

        let body = build_submit_response(&response_id);
        let response = format!(
            "HTTP/1.1 202 Accepted\r\nContent-Type: text/xml\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = socket.write_all(response.as_bytes());
        let _ = socket.flush();
    });

    (format!("http://{addr}/ws/calculator"), headers_rx, handle)
}

/// §4: SOAPAction in Anführungszeichen, Content-Type `text/xml; charset=utf-8`,
/// POST auf den konfigurierten Pfad. Eine 202-Antwort mit bestätigter
/// `calculation_id` ist Erfolg; eine 202-Antwort mit fremder
/// `calculation_id` ist kein erfolgreicher SOAP-Aufruf.
#[tokio::test(flavor = "multi_thread")]
async fn soap_client_confirms_calculation_id_of_202_response() {
    let (url, headers_rx, server) = spawn_soap_server(SENT_UUID);
    let client = HttpSoapClient::new(url).expect("SOAP-Client muss sich bauen lassen");
    let outcome = client.submit(&submit_request(), None).await;
    assert!(
        outcome.is_ok(),
        "202 mit bestätigter calculation_id muss ein Erfolg sein"
    );

    server.join().unwrap();
    let headers = headers_rx.recv().unwrap().to_ascii_lowercase();
    assert!(
        headers.contains("post /ws/calculator http/1.1"),
        "SOAP-Aufruf muss als POST auf den konfigurierten Pfad gehen: {headers}"
    );
    assert!(
        headers.contains(&format!(
            "soapaction: \"{}\"",
            SOAP_ACTION.to_ascii_lowercase()
        )),
        "SOAPAction muss in Anführungszeichen gesendet werden: {headers}"
    );
    assert!(
        headers.contains("content-type: text/xml; charset=utf-8"),
        "SOAP-Request muss text/xml; charset=utf-8 senden: {headers}"
    );

    let (url, _headers_rx, server) = spawn_soap_server(OTHER_UUID);
    let client = HttpSoapClient::new(url).expect("SOAP-Client muss sich bauen lassen");
    let outcome = client.submit(&submit_request(), None).await;
    assert!(
        outcome.is_err(),
        "202 mit fremder calculation_id darf kein erfolgreicher SOAP-Aufruf sein"
    );
    server.join().unwrap();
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
        soap_client: None,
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
// Devil-Gate: SOAP-202-Pfad und gRPC-Relay (SPECS §4/§3, AGENTS.md)
// ---------------------------------------------------------------------

/// Lokaler HTTP-Server, der genau eine Anfrage annimmt und mit der
/// übergebenen Statuszeile und dem Body antwortet.
fn spawn_http_server(
    status_line: &'static str,
    body: String,
) -> (String, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Fake-SOAP-Server muss binden");
    let addr = listener.local_addr().unwrap();
    let handle = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().expect("SOAP-Verbindung annehmen");
        let mut received: Vec<u8> = Vec::new();
        let mut buffer = [0u8; 4096];
        while !received.windows(4).any(|window| window == b"\r\n\r\n") {
            match socket.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(n) => received.extend_from_slice(&buffer[..n]),
            }
        }
        let response = format!(
            "HTTP/1.1 {status_line}\r\nContent-Type: text/xml\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = socket.write_all(response.as_bytes());
        let _ = socket.flush();
    });
    (format!("http://{addr}/ws/calculator"), handle)
}

/// Baut eine Annahme-Antwort mit frei wählbarem Status.
fn submit_response_with_status(id: &str, status: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"><soapenv:Body>\
<calc:SubmitCalculationResponse xmlns:calc=\"{CALC_NS}\">\
<calc:calculation_id>{id}</calc:calculation_id>\
<calc:status>{status}</calc:status>\
</calc:SubmitCalculationResponse></soapenv:Body></soapenv:Envelope>"
    )
}

/// SPECS §4: Nur HTTP 202 mit Status `accepted` und bestätigter
/// `calculation_id` ist ein erfolgreicher SOAP-Aufruf.
#[tokio::test(flavor = "multi_thread")]
async fn soap_client_rejects_202_with_non_accepted_status() {
    let (url, server) =
        spawn_http_server("202 Accepted", submit_response_with_status(SENT_UUID, "rejected"));
    let client = HttpSoapClient::new(url).expect("SOAP-Client muss sich bauen lassen");
    let outcome = client.submit(&submit_request(), None).await;
    server.join().unwrap();
    match outcome {
        Err(SoapError::Transport(_)) => {}
        other => panic!("202 mit status != accepted muss ein Transportfehler sein, war {other:?}"),
    }
}

/// SPECS §4: Eine 202-Antwort mit kaputtem Body ist kein Erfolg.
#[tokio::test(flavor = "multi_thread")]
async fn soap_client_rejects_202_with_malformed_body() {
    let (url, server) = spawn_http_server("202 Accepted", "kein XML".to_string());
    let client = HttpSoapClient::new(url).expect("SOAP-Client muss sich bauen lassen");
    let outcome = client.submit(&submit_request(), None).await;
    server.join().unwrap();
    match outcome {
        Err(SoapError::Transport(_)) => {}
        other => panic!("202 mit kaputtem Body muss ein Transportfehler sein, war {other:?}"),
    }
}

/// SPECS §4: Jede Nicht-202-Antwort ist ein Fehler – 200 ist kein Erfolg,
/// 5xx ist Infrastrukturfehler, 4xx mit Fault wird als Client-Fault
/// übernommen.
#[tokio::test(flavor = "multi_thread")]
async fn soap_client_treats_non_202_responses_as_errors() {
    // 200 mit scheinbar gültiger Annahme-Antwort: trotzdem kein Erfolg.
    let (url, server) =
        spawn_http_server("200 OK", submit_response_with_status(SENT_UUID, "accepted"));
    let client = HttpSoapClient::new(url).expect("SOAP-Client muss sich bauen lassen");
    let outcome = client.submit(&submit_request(), None).await;
    server.join().unwrap();
    match outcome {
        Err(SoapError::Transport(_)) => {}
        other => panic!("200 ist kein erfolgreicher SOAP-Aufruf, war {other:?}"),
    }

    // 500: Infrastruktur-/Envelope-Fehler, kein Erfolg.
    let (url, server) = spawn_http_server("500 Internal Server Error", String::new());
    let client = HttpSoapClient::new(url).expect("SOAP-Client muss sich bauen lassen");
    let outcome = client.submit(&submit_request(), None).await;
    server.join().unwrap();
    match outcome {
        Err(SoapError::Transport(_)) => {}
        other => panic!("500 muss ein Transportfehler sein, war {other:?}"),
    }

    // 400 mit SOAP-Fault: der faultstring wird als Client-Fault übernommen.
    let (url, server) = spawn_http_server(
        "400 Bad Request",
        build_soap_fault(SoapFaultCode::Client, "Ungültige Eingabe."),
    );
    let client = HttpSoapClient::new(url).expect("SOAP-Client muss sich bauen lassen");
    let outcome = client.submit(&submit_request(), None).await;
    server.join().unwrap();
    match outcome {
        Err(SoapError::Fault(text)) => assert_eq!(text, "Ungültige Eingabe."),
        other => panic!("400 mit Fault muss ein Client-Fault sein, war {other:?}"),
    }
}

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
            assert!(!err.to_string().is_empty(), "IO-Fehler muss eine Meldung tragen");
        }
    }
}
