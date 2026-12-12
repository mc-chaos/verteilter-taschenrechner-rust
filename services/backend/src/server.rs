//! SOAP-/WSDL-/Health-Handler und axum-Router des Backends
//! (`calc_backend::server`).
//!
//! `handle_soap`, `handle_wsdl` und `handle_healthz` bilden den synchronen,
//! testbaren Kern des SOAP-1.1-Servers aus `docs/SPECS.md` Abschnitt 4.
//! `router` verdrahtet sie mit `axum` zu den HTTP-Routen
//! `POST /ws/calculator`, `GET /ws/calculator.wsdl` und `GET /healthz`.

use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;

use calc_core::soap::{
    build_soap_fault, build_submit_response, build_wsdl, parse_submit_request, SoapFaultCode,
    SOAP_REQUEST_LIMIT_BYTES, SOAP_SIZE_MESSAGE,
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
#[derive(Clone)]
pub struct AppState {
    /// Worker; `None`, solange der Dienst nicht initialisiert ist.
    pub worker: Option<Arc<Worker>>,
    /// Konfigurierter SOAP-Endpunkt für die WSDL.
    pub soap_endpoint: String,
}

/// Baut den `axum`-Router aus dem Anwendungszustand.
///
/// Registriert `POST /ws/calculator`, `GET /ws/calculator.wsdl` und
/// `GET /healthz`; jeder unbekannte Pfad liefert `404`.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/ws/calculator", post(soap_handler))
        .route("/ws/calculator.wsdl", get(wsdl_handler))
        .route("/healthz", get(healthz_handler))
        .with_state(state)
}

/// Behandelt einen SOAP-`SubmitCalculationRequest`.
///
/// Gültige Aufträge werden angenommen (202), fachlich oder strukturell
/// ungültige mit einem Client-Fault (400), ein nicht initialisierter oder
/// ausgelasteter Dienst mit einem Server-Fault (503) beantwortet. Der
/// Worker-Task wird asynchron eingeplant; das Pending-Permit wird erst nach
/// Abschluss der Verarbeitung freigegeben.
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

    let permit = match worker.try_reserve() {
        Ok(permit) => permit,
        Err(_) => return soap_fault(503, SoapFaultCode::Server, BUSY_MESSAGE),
    };

    let calculation_id = calc.calculation_id().to_string();
    let worker = Arc::clone(worker);
    let traceparent = traceparent.map(str::to_string);
    // Die Annahme ist synchron; die Verarbeitung läuft asynchron weiter.
    // Ein Store-Fehler publiziert bereits ein Fehlerereignis; ein
    // Publikationsfehler hat keinen bestätigten Ergebnisweg (SPECS §5).
    tokio::spawn(async move {
        let _permit = permit;
        let _ = worker.process_one(calc, traceparent.as_deref()).await;
    });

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

/// axum-Handler für `POST /ws/calculator`.
///
/// Der Body wird bewusst nicht über den `Bytes`-Extractor gelesen: dessen
/// axum-Default-Limit (2 MiB) würde Bodies darüber als Framework-413
/// abweisen. Stattdessen wird höchstens ein Byte über dem SOAP-Limit gelesen
/// und jeder größere Body als spezifizierter Client-Fault beantwortet.
async fn soap_handler(State(state): State<AppState>, headers: HeaderMap, body: Body) -> Response {
    let traceparent = headers
        .get("traceparent")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let body = match to_bytes(body, SOAP_REQUEST_LIMIT_BYTES + 1).await {
        Ok(body) => body,
        Err(_) => {
            return into_response(soap_fault(400, SoapFaultCode::Client, SOAP_SIZE_MESSAGE));
        }
    };
    into_response(handle_soap(&state, &body, traceparent.as_deref()))
}

/// axum-Handler für `GET /ws/calculator.wsdl`.
async fn wsdl_handler(State(state): State<AppState>) -> Response {
    into_response(handle_wsdl(&state.soap_endpoint))
}

/// axum-Handler für `GET /healthz`.
async fn healthz_handler() -> Response {
    into_response(handle_healthz())
}

/// Konvertiert eine `HttpResponse` in eine axum-`Response`.
fn into_response(response: HttpResponse) -> Response {
    let status = StatusCode::from_u16(response.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, response.content_type)
        .body(Body::from(response.body))
        .expect("Antwort-Body ist gültig")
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
