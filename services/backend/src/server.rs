//! SOAP-/WSDL-/Health-Handler des Backends (`calc_backend::server`).
//!
//! Die Handler bilden den synchronen, testbaren Kern des SOAP-1.1-Servers
//! aus `docs/SPECS.md` Abschnitt 4. Die Verdrahtung mit `axum`/`tokio` liegt
//! außerhalb dieses Vertrags.

use std::sync::Arc;

use calc_core::soap::{
    build_soap_fault, build_submit_response, build_wsdl, parse_submit_request, SoapFaultCode,
};

use crate::domain::ValidatedCalculation;
use crate::worker::Worker;

/// Meldung für ein erschöpftes Pending-Limit (SPECS §4).
const BUSY_MESSAGE: &str = "Der Berechnungsdienst ist ausgelastet; bitte später erneut versuchen.";
/// Meldung für einen nicht initialisierten Worker (SPECS §4).
const UNINITIALIZED_MESSAGE: &str = "Der Berechnungsdienst ist nicht initialisiert.";

/// Einfache HTTP-Antwort für den Vertragstest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    /// HTTP-Statuscode.
    pub status: u16,
    /// `Content-Type` der Antwort.
    pub content_type: String,
    /// Antwort-Body.
    pub body: String,
}

/// Geteilter Anwendungszustand des SOAP-Servers.
pub struct AppState {
    /// Worker; `None`, solange der Dienst nicht initialisiert ist.
    pub worker: Option<Arc<Worker>>,
    /// Konfigurierter SOAP-Endpunkt für die WSDL.
    pub soap_endpoint: String,
}

/// Behandelt einen SOAP-`SubmitCalculationRequest`.
///
/// Gültige Aufträge werden angenommen (202), fachlich oder strukturell
/// ungültige mit einem Client-Fault (400), ein nicht initialisierter oder
/// ausgelasteter Dienst mit einem Server-Fault (503) beantwortet.
pub fn handle_soap(state: &AppState, body: &[u8], traceparent: Option<&str>) -> HttpResponse {
    let worker = match &state.worker {
        Some(worker) => worker,
        None => return soap_fault(503, SoapFaultCode::Server, UNINITIALIZED_MESSAGE),
    };

    let request = match parse_submit_request(body) {
        Ok(request) => request,
        Err(err) => {
            let status = match err.fault_code() {
                SoapFaultCode::Client => 400,
                SoapFaultCode::Server => 503,
            };
            return soap_fault(status, err.fault_code(), &err.to_string());
        }
    };

    let calc = match ValidatedCalculation::from_request(&request) {
        Ok(calc) => calc,
        Err(err) => return soap_fault(400, SoapFaultCode::Client, &err.to_string()),
    };

    let _permit = match worker.try_reserve() {
        Ok(permit) => permit,
        Err(_) => return soap_fault(503, SoapFaultCode::Server, BUSY_MESSAGE),
    };

    let calculation_id = calc.calculation_id().to_string();
    // Die Annahme ist synchron; der Worker persistiert und veröffentlicht.
    // Ein Store-Fehler publiziert bereits ein Fehlerereignis; ein
    // Publikationsfehler hat keinen bestätigten Ergebnisweg (SPECS §5).
    let _ = worker.process_one(calc, traceparent);
    http_response(202, "text/xml", build_submit_response(&calculation_id))
}

/// Liefert die WSDL-1.1-Beschreibung des Calculator-Service.
pub fn handle_wsdl(endpoint: &str) -> HttpResponse {
    http_response(200, "text/xml", build_wsdl(endpoint))
}

/// Liveness-Probe des Backends.
pub fn handle_healthz() -> HttpResponse {
    http_response(200, "application/json", "{\"status\":\"ok\"}".to_string())
}

/// Baut eine einfache `HttpResponse`.
fn http_response(status: u16, content_type: &str, body: String) -> HttpResponse {
    HttpResponse {
        status,
        content_type: content_type.to_string(),
        body,
    }
}

/// Baut eine SOAP-Fault-Antwort.
fn soap_fault(status: u16, code: SoapFaultCode, message: &str) -> HttpResponse {
    http_response(status, "text/xml", build_soap_fault(code, message))
}
