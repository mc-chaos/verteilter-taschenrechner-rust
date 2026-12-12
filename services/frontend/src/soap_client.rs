//! reqwest-SOAP-Client des Frontends (`calc_frontend::soap_client`).

use std::time::Duration;

use async_trait::async_trait;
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
            .timeout(READ_TIMEOUT)
            .build()
            .map_err(|err| {
                SoapError::Transport(format!("SOAP-Client konnte nicht erstellt werden: {err}"))
            })?;
        Ok(Self {
            client,
            backend_soap_url,
        })
    }
}

#[async_trait]
impl SoapClient for HttpSoapClient {
    async fn submit(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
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

        let response = builder
            .send()
            .await
            .map_err(|err| SoapError::Transport(format!("Backend nicht erreichbar: {err}")))?;
        let status = response.status();
        if status == reqwest::StatusCode::ACCEPTED {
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

/// Liest den Fehler-Body höchstens bis `ERROR_BODY_LIMIT_BYTES` und kürzt
/// ihn UTF-8-sicher.
async fn read_error_body(mut response: reqwest::Response) -> String {
    let mut collected: Vec<u8> = Vec::new();
    while collected.len() < ERROR_BODY_LIMIT_BYTES {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                let remaining = ERROR_BODY_LIMIT_BYTES - collected.len();
                let take = chunk.len().min(remaining);
                collected.extend_from_slice(&chunk[..take]);
                if take < chunk.len() {
                    break;
                }
            }
            Ok(None) => break,
            Err(_) => break,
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
