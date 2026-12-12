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

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Request};
use axum::response::Response;
use calc_core::soap::{build_submit_response, SubmitCalculationRequest};
use calc_frontend::api::{router, AppState};
use calc_frontend::otel::OtelGateway;
use calc_frontend::ports::{ForwardError, OtelForwarder, Signal, SoapClient};
use calc_frontend::soap_client::{HttpSoapClient, SOAP_ACTION};
use http_body_util::BodyExt;
use tower::ServiceExt;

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
