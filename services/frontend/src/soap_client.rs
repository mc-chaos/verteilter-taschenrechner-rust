//! reqwest-SOAP-Client des Frontends (`calc_frontend::soap_client`).

use std::pin::Pin;
use std::task::Poll;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, Bytes, HttpBody};
use calc_core::soap::SubmitCalculationRequest;

use crate::ports::{SoapClient, SoapError};

/// Normierter SOAPAction-Vertrag aus `docs/SPECS.md` §4 (unquoted, wird beim
/// Senden in Anführungszeichen gesetzt).
pub const SOAP_ACTION: &str = "urn:verteilter-taschenrechner:soap:v1#SubmitCalculation";
/// Connect-Timeout Frontend → Backend (docs/SPECS.md §5).
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(1);
/// Read-Timeout Frontend → Backend (docs/SPECS.md §5).
pub const READ_TIMEOUT: Duration = Duration::from_secs(2);

const SOAP_ENVELOPE_NAMESPACE: &str = "http://schemas.xmlsoap.org/soap/envelope/";
const SOAP_NAMESPACE: &str = "urn:verteilter-taschenrechner:soap:v1";
/// Obergrenze für den aus einer Fehlerantwort gelesenen Body (64 KiB).
const ERROR_BODY_LIMIT_BYTES: usize = 65536;

/// SOAP-1.1-Client auf Basis von `reqwest`.
pub struct HttpSoapClient {
    client: reqwest::Client,
    backend_soap_url: String,
}

impl HttpSoapClient {
    /// Erzeugt einen Client mit den spezifizierten Timeouts.
    pub fn new(backend_soap_url: String) -> Result<Self, SoapError> {
        let client = reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .map_err(|err| {
                SoapError::Transport(format!("SOAP-Client konnte nicht erstellt werden: {err}"))
            })?;
        Ok(Self {
            client,
            backend_soap_url,
        })
    }

    /// Sendet den Envelope, optional mit Bearer-Token fuer das Backend.
    async fn send(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
        bearer_token: Option<&str>,
    ) -> Result<(), SoapError> {
        let envelope = build_submit_envelope(request);
        let mut builder = self
            .client
            .post(&self.backend_soap_url)
            .header("SOAPAction", format!("\"{SOAP_ACTION}\""))
            .header("Content-Type", "text/xml; charset=utf-8")
            .body(envelope);
        if let Some(traceparent) = traceparent {
            builder = builder.header("traceparent", traceparent);
        }
        if let Some(token) = bearer_token {
            builder = builder.header("Authorization", format!("Bearer {token}"));
        }

        let response = builder
            .send()
            .await
            .map_err(|err| SoapError::Transport(format!("Backend nicht erreichbar: {err}")))?;
        let status = response.status();
        if status == reqwest::StatusCode::ACCEPTED {
            let body = read_accepted_body(response).await?;
            let confirmed = calc_core::soap::parse_submit_response(&body)
                .map_err(|err| SoapError::Transport(format!("SOAP-Antwort ist ungültig: {err}")))?;
            if confirmed.status != "accepted" {
                return Err(SoapError::Transport(format!(
                    "SOAP-Antwort meldet einen unerwarteten Status: {}",
                    confirmed.status
                )));
            }
            if confirmed.calculation_id != request.calculation_id {
                return Err(SoapError::Transport(format!(
                    "SOAP-Antwort bestätigt eine fremde calculation_id: {} statt {}.",
                    confirmed.calculation_id, request.calculation_id
                )));
            }
            Ok(())
        } else if status.is_client_error() {
            let body = read_error_body(response).await;
            Err(SoapError::Fault(extract_faultstring(&body)))
        } else {
            Err(SoapError::Transport(format!(
                "Unerwarteter Backend-Status: {status}"
            )))
        }
    }
}

#[async_trait]
impl SoapClient for HttpSoapClient {
    async fn submit(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
    ) -> Result<(), SoapError> {
        self.send(request, traceparent, None).await
    }

    async fn submit_authenticated(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
        bearer_token: &str,
    ) -> Result<(), SoapError> {
        self.send(request, traceparent, Some(bearer_token)).await
    }
}

/// Testbare Naht für das Einlesen eines Fehler-Bodys: eine Quelle, die
/// asynchron den nächsten Daten-Chunk liefert (das Gegenstück zu
/// `Stream<Item = Result<Bytes, E>>`).
#[async_trait]
pub trait ChunkSource {
    /// Fehlertyp der Quelle.
    type Error;

    /// Liefert den nächsten Daten-Chunk oder `None` am Ende der Quelle.
    async fn next_chunk(&mut self) -> Result<Option<Bytes>, Self::Error>;
}

#[async_trait]
impl ChunkSource for reqwest::Response {
    type Error = reqwest::Error;

    async fn next_chunk(&mut self) -> Result<Option<Bytes>, reqwest::Error> {
        self.chunk().await
    }
}

/// Adapter: jeder `http_body::Body` (über den axum-Re-Export `HttpBody`)
/// ist als Naht nutzbar, ohne dass das Frontend `http-body` direkt kennt.
#[async_trait]
impl ChunkSource for Body {
    type Error = axum::Error;

    async fn next_chunk(&mut self) -> Result<Option<Bytes>, axum::Error> {
        std::future::poll_fn(|cx| loop {
            match Pin::new(&mut *self).poll_frame(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(None) => return Poll::Ready(Ok(None)),
                Poll::Ready(Some(Err(err))) => return Poll::Ready(Err(err)),
                Poll::Ready(Some(Ok(frame))) => {
                    if let Ok(data) = frame.into_data() {
                        return Poll::Ready(Ok(Some(data)));
                    }
                }
            }
        })
        .await
    }
}

/// Liest den Body einer angenommenen Antwort gekappt ein. Lesefehler werden
/// gemeldet, damit das Read-Timeout nicht stillschweigend als Erfolg endet.
async fn read_accepted_body<S>(mut source: S) -> Result<Vec<u8>, SoapError>
where
    S: ChunkSource,
    S::Error: std::fmt::Display,
{
    let mut collected: Vec<u8> = Vec::new();
    while collected.len() < ERROR_BODY_LIMIT_BYTES {
        match source.next_chunk().await {
            Ok(Some(chunk)) => {
                if chunk.is_empty() {
                    break;
                }
                let remaining = ERROR_BODY_LIMIT_BYTES - collected.len();
                let take = chunk.len().min(remaining);
                collected.extend_from_slice(&chunk[..take]);
                if take < chunk.len() {
                    break;
                }
            }
            Ok(None) => break,
            Err(err) => {
                return Err(SoapError::Transport(format!(
                    "SOAP-Antwort konnte nicht gelesen werden: {err}"
                )));
            }
        }
    }
    Ok(collected)
}

/// Liest den Fehler-Body höchstens bis `ERROR_BODY_LIMIT_BYTES` und kürzt
/// ihn UTF-8-sicher. Ein leerer Chunk, das erreichte Limit oder ein
/// Lesefehler beendet die Schleife; bereits gelesene Bytes bleiben erhalten.
pub async fn read_error_body<S>(mut source: S) -> String
where
    S: ChunkSource,
{
    let mut collected: Vec<u8> = Vec::new();
    while collected.len() < ERROR_BODY_LIMIT_BYTES {
        let chunk = match source.next_chunk().await {
            Ok(Some(chunk)) => chunk,
            Ok(None) | Err(_) => break,
        };
        let remaining = ERROR_BODY_LIMIT_BYTES - collected.len();
        let take = chunk.len().min(remaining);
        collected.extend_from_slice(&chunk[..take]);
        if take == 0 || take < chunk.len() {
            break;
        }
    }
    let text = String::from_utf8_lossy(&collected).into_owned();
    crate::truncate_utf8(&text, ERROR_BODY_LIMIT_BYTES).to_string()
}

/// Baut den SOAP-1.1-`SubmitCalculationRequest`-Envelope.
fn build_submit_envelope(request: &SubmitCalculationRequest) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
<soapenv:Envelope xmlns:soapenv=\"{envelope}\">\
<soapenv:Body>\
<calc:SubmitCalculationRequest xmlns:calc=\"{calc}\">\
<calc:calculation_id>{id}</calc:calculation_id>\
<calc:operand_a>{a}</calc:operand_a>\
<calc:operator>{op}</calc:operator>\
<calc:operand_b>{b}</calc:operand_b>\
</calc:SubmitCalculationRequest>\
</soapenv:Body>\
</soapenv:Envelope>",
        envelope = SOAP_ENVELOPE_NAMESPACE,
        calc = SOAP_NAMESPACE,
        id = xml_escape(&request.calculation_id),
        a = xml_escape(&request.operand_a),
        op = xml_escape(&request.operator),
        b = xml_escape(&request.operand_b),
    )
}

/// Extrahiert den `faultstring` aus einer SOAP-Fault-Antwort.
fn extract_faultstring(body: &str) -> String {
    const OPEN: &str = "<faultstring>";
    const CLOSE: &str = "</faultstring>";
    if let Some(start) = body.find(OPEN) {
        let rest = &body[start + OPEN.len()..];
        if let Some(end) = rest.find(CLOSE) {
            return rest[..end].to_string();
        }
    }
    body.to_string()
}

/// Escaped XML-Sonderzeichen in Text- und Attributwerten.
fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}
