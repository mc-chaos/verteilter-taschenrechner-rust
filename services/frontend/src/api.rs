//! REST-Handler und axum-Router des Frontends (`calc_frontend::api`).

use std::pin::Pin;
use std::sync::Arc;
use std::time::Instant;

use axum::body::{Body, Bytes, HttpBody};
use axum::extract::{Extension, FromRequest, Path, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::from_fn_with_state;
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;
use serde_json::{json, Number};
use uuid::Uuid;

use calc_core::otel::{SpanLink, TraceParent};
use calc_core::soap::SubmitCalculationRequest;
use calc_core::{CalcError, Decimal, Operand, DIVISION_BY_ZERO_MESSAGE};

use crate::auth::{require_session, validate_backend_token, AuthState, Authenticated};
use crate::otel::OtelGateway;
use crate::ports::{
    BackendClient, BackendError, HealthChecker, HistoryEntry, HistoryOwner, HistoryReader,
    ResultReader, Signal, StreamOutcome,
};
use crate::telemetry::{self, RequestOutcome};

// Wörtliche Meldungen aus docs/SPECS.md §3.
const SOAP_UNBOUND_DETAIL: &str = "SOAP-Client ist noch nicht bereit.";
const READER_UNBOUND_DETAIL: &str = "Redis-Reader ist noch nicht bereit.";
const HISTORY_UNBOUND_DETAIL: &str = "Historien-Reader ist noch nicht bereit.";
const OTEL_UNBOUND_DETAIL: &str = "OTel-Gateway ist noch nicht bereit.";
const SOAP_FAULT_PREFIX: &str = "Das Backend hat die Berechnung abgelehnt: ";
const SOAP_TRANSPORT_PREFIX: &str = "Der SOAP-Aufruf an das Backend ist fehlgeschlagen: ";
const BACKEND_ERROR_DETAIL: &str =
    "Die Backend-Berechnung ist fehlgeschlagen: Berechnung fehlgeschlagen";
const PUBLISH_ERROR_DETAIL: &str =
    "Die Veröffentlichung des Berechnungsergebnisses ist fehlgeschlagen.";
const REDIS_DOWN_DETAIL: &str =
    "Der Redis-Stream ist nicht erreichbar: Der Redis-Stream konnte nicht gelesen werden.";
const WAIT_TIMEOUT_DETAIL: &str =
    "Beim Warten auf das Berechnungsergebnis ist eine Zeitüberschreitung aufgetreten.";
const OTLP_LIMIT_DETAIL: &str = "OTLP-Payload überschreitet das Limit von 262144 Bytes.";
const OTLP_TYPE_DETAIL: &str =
    "Nur application/json oder application/x-protobuf werden unterstützt.";
const OTLP_LENGTH_DETAIL: &str = "Der Content-Length-Header ist ungültig.";
const OTLP_BODY_DETAIL: &str = "Der OTLP-Payload konnte nicht gelesen werden.";
const COLLECTOR_DOWN_PREFIX: &str = "Der OTel-Collector ist nicht erreichbar: ";

const OTLP_LIMIT_BYTES: usize = 262144;
/// Obergrenze für den aus dem SOAP-Fehler übernommenen Fehlertext (64 KiB).
const SOAP_ERROR_TEXT_LIMIT_BYTES: usize = 65536;

/// Geteilter Anwendungszustand des Frontends.
#[derive(Clone)]
pub struct AppState {
    /// Backend-Client (gRPC); `None`, solange nicht gebunden.
    pub backend_client: Option<Arc<dyn BackendClient>>,
    /// Redis-XREAD-Reader; `None`, solange nicht gebunden.
    pub result_reader: Option<Arc<dyn ResultReader>>,
    /// PostgreSQL-Verlaufs-Reader; `None`, solange nicht gebunden.
    pub history_reader: Option<Arc<dyn HistoryReader>>,
    /// Readiness-Prüfer; `None`, solange nicht gebunden.
    pub health: Option<Arc<dyn HealthChecker>>,
    /// OTLP-Gateway; `None`, solange nicht gebunden.
    pub otel: Option<Arc<OtelGateway>>,
}

/// OTLP-Body, der das Größenlimit schon beim Einlesen durchsetzt.
///
/// Der `Bytes`-Extractor würde oberhalb des axum-Standardlimits von 2 MiB mit
/// dem Framework-Text antworten. §3 verlangt aber für **jede** Payload über
/// 262144 Byte die wörtliche Meldung, deshalb liest dieser Extractor selbst
/// und bricht beim ersten Chunk über dem Limit ab.
struct OtlpBody(Bytes);

impl<S> FromRequest<S> for OtlpBody
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(request: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let mut body = request.into_body();
        let mut collected: Vec<u8> = Vec::new();
        loop {
            match std::future::poll_fn(|cx| Pin::new(&mut body).poll_frame(cx)).await {
                Some(Ok(frame)) => {
                    let Ok(data) = frame.into_data() else {
                        continue;
                    };
                    if collected.len() + data.len() > OTLP_LIMIT_BYTES {
                        return Err(detail_response(
                            StatusCode::PAYLOAD_TOO_LARGE,
                            OTLP_LIMIT_DETAIL,
                        ));
                    }
                    collected.extend_from_slice(&data);
                }
                Some(Err(_)) => {
                    return Err(detail_response(StatusCode::BAD_REQUEST, OTLP_BODY_DETAIL));
                }
                None => break,
            }
        }
        Ok(OtlpBody(Bytes::from(collected)))
    }
}

/// Baut den `axum`-Router aus dem Anwendungszustand.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/calculate", post(calculate_handler))
        .route("/api/history", get(history_handler))
        .route("/api/health", get(health_handler))
        .route("/healthz", get(healthz_handler))
        .route("/otel/v1/traces", post(otel_traces_handler))
        .route("/otel/v1/metrics", post(otel_metrics_handler))
        .route("/otel/v1/logs", post(otel_logs_handler))
        .with_state(state)
}

/// Baut den authentifizierten Router des BFF.
///
/// `/api/calculate`, `/api/history`, `/api/results/{id}` und die OTLP-Pfade
/// verlangen eine Session; `/auth/login`, der Callback und `/auth/logout`
/// bilden den OIDC-Ablauf. Nur `/healthz` und `/api/health` bleiben offen
/// (docs/SPECS.md §15, FR-05). Anonyme Telemetrie wird verworfen
/// (docs/design-auth.md Abschnitt 5).
pub fn router_with_auth(state: AppState, auth: AuthState) -> Router {
    let protected = Router::new()
        .route("/api/calculate", post(calculate_authenticated))
        .route("/api/history", get(history_authenticated))
        .route("/api/results/{id}", get(result_handler))
        .route("/otel/v1/traces", post(otel_traces_handler))
        .route("/otel/v1/metrics", post(otel_metrics_handler))
        .route("/otel/v1/logs", post(otel_logs_handler))
        .route_layer(from_fn_with_state(auth.clone(), require_session));

    let auth_pages: Router<AppState> = Router::new()
        .route("/auth/login", get(crate::auth::login_handler))
        .route("/auth/callback", get(crate::auth::callback_handler))
        .route(
            "/login/oauth2/code/rauthy",
            get(crate::auth::callback_handler),
        )
        .route("/auth/logout", get(crate::auth::logout_handler));

    let open: Router<AppState> = Router::new()
        .route("/api/health", get(health_handler))
        .route("/healthz", get(healthz_handler));

    protected
        .merge(auth_pages)
        .merge(open)
        .layer(Extension(auth))
        .with_state(state)
}

/// Zeichnet den Zähler `calculator.frontend.requests` beim Verlassen des
/// Handlers auf. Standard ist `rejected`; Erfolgs- und Infrastrukturpfade
/// setzen ihr Ergebnis explizit.
struct RequestGuard {
    operator: String,
    outcome: RequestOutcome,
}

impl RequestGuard {
    fn new() -> Self {
        Self {
            operator: telemetry::OPERATOR_UNKNOWN.to_string(),
            outcome: RequestOutcome::Rejected,
        }
    }

    fn set_operator(&mut self, operator: &str) {
        self.operator = operator.to_string();
    }

    fn set_outcome(&mut self, outcome: RequestOutcome) {
        self.outcome = outcome;
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        telemetry::record_request(&self.operator, self.outcome);
    }
}

/// Behandelt `POST /api/calculate` (ohne Session, fuer den bestehenden
/// Router-Vertrag).
async fn calculate_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    calculate_inner(state, None, None, headers, body).await
}

/// Behandelt `POST /api/calculate` mit Session.
async fn calculate_authenticated(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthState>,
    Extension(authenticated): Extension<Authenticated>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    calculate_inner(state, Some(&auth), Some(&authenticated), headers, body).await
}

/// Ein Operand aus dem JSON-Body, ohne `serde_json::Value`.
///
/// Die Varianten bilden genau die Fälle ab, die `parse_operand` unterscheidet:
/// Text und Zahl werden geparst, `Bool` wird abgelehnt, `Null`, `Array` und
/// `Object` gelten als nicht unterstützt. Arrays und Objekte werden vollständig
/// konsumiert, ohne ihren Inhalt zwischenzuspeichern.
enum JsonOperand {
    Str(String),
    Num(Number),
    Null,
    Bool,
    Array,
    Object,
}

impl<'de> Deserialize<'de> for JsonOperand {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct OperandVisitor;

        impl<'de> serde::de::Visitor<'de> for OperandVisitor {
            type Value = JsonOperand;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("ein JSON-Wert")
            }

            fn visit_bool<E>(self, _value: bool) -> Result<Self::Value, E> {
                Ok(JsonOperand::Bool)
            }

            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
                Ok(JsonOperand::Num(Number::from(value)))
            }

            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
                Ok(JsonOperand::Num(Number::from(value)))
            }

            fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Number::from_f64(value)
                    .map(JsonOperand::Num)
                    .ok_or_else(|| E::custom("keine gültige JSON-Zahl"))
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
                Ok(JsonOperand::Str(value.to_string()))
            }

            fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
                Ok(JsonOperand::Str(value))
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(JsonOperand::Null)
            }

            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(JsonOperand::Null)
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
                Ok(JsonOperand::Array)
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                while map
                    .next_entry::<serde::de::IgnoredAny, serde::de::IgnoredAny>()?
                    .is_some()
                {}
                Ok(JsonOperand::Object)
            }
        }

        deserializer.deserialize_any(OperandVisitor)
    }
}

/// Der Operator aus dem JSON-Body, ohne `serde_json::Value`.
///
/// Nur ein String kann ein gültiges Symbol tragen; jeder andere JSON-Typ wird
/// konsumiert und als `Other` gemeldet, damit er wie bisher als
/// `InvalidOperator` beantwortet wird.
enum JsonOperator {
    Str(String),
    Other,
}

impl<'de> Deserialize<'de> for JsonOperator {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct OperatorVisitor;

        impl<'de> serde::de::Visitor<'de> for OperatorVisitor {
            type Value = JsonOperator;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("ein JSON-Wert")
            }

            fn visit_bool<E>(self, _value: bool) -> Result<Self::Value, E> {
                Ok(JsonOperator::Other)
            }

            fn visit_i64<E>(self, _value: i64) -> Result<Self::Value, E> {
                Ok(JsonOperator::Other)
            }

            fn visit_u64<E>(self, _value: u64) -> Result<Self::Value, E> {
                Ok(JsonOperator::Other)
            }

            fn visit_f64<E>(self, _value: f64) -> Result<Self::Value, E> {
                Ok(JsonOperator::Other)
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
                Ok(JsonOperator::Str(value.to_string()))
            }

            fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
                Ok(JsonOperator::Str(value))
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(JsonOperator::Other)
            }

            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(JsonOperator::Other)
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
                Ok(JsonOperator::Other)
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                while map
                    .next_entry::<serde::de::IgnoredAny, serde::de::IgnoredAny>()?
                    .is_some()
                {}
                Ok(JsonOperator::Other)
            }
        }

        deserializer.deserialize_any(OperatorVisitor)
    }
}

/// Getippter Request-Body von `POST /api/calculate`.
///
/// Text und Zahl sind als Operanden erlaubt. Ein explizites `null` ist kein
/// fehlendes Feld, sondern `Some(JsonOperand::Null)`; nur ein wirklich
/// abwesender Schlüssel ist `None`.
struct CalculateBody {
    operand_a: Option<JsonOperand>,
    operator: Option<JsonOperator>,
    operand_b: Option<JsonOperand>,
}

impl<'de> Deserialize<'de> for CalculateBody {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct BodyVisitor;

        impl<'de> serde::de::Visitor<'de> for BodyVisitor {
            type Value = CalculateBody;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("ein JSON-Objekt")
            }

            fn visit_map<A>(self, mut map: A) -> Result<CalculateBody, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut body = CalculateBody {
                    operand_a: None,
                    operator: None,
                    operand_b: None,
                };
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "operand_a" => body.operand_a = Some(map.next_value()?),
                        "operator" => body.operator = Some(map.next_value()?),
                        "operand_b" => body.operand_b = Some(map.next_value()?),
                        // Unbekannte Felder bleiben wie bisher ignoriert.
                        _ => {
                            map.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(body)
            }
        }

        deserializer.deserialize_map(BodyVisitor)
    }
}

/// Gemeinsame Berechnungslogik.
///
/// Mit `authenticated` wird der User-Token vor dem SOAP-Aufruf gegen einen
/// Backend-Token getauscht (Audience `backend`, `sub` bleibt erhalten). Der
/// Eigentuemer kommt nie aus dem Request.
async fn calculate_inner(
    state: AppState,
    auth: Option<&AuthState>,
    authenticated: Option<&Authenticated>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let traceparent = headers
        .get("traceparent")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let trace_parent = traceparent.as_deref().and_then(TraceParent::parse);
    let mut request_metrics = RequestGuard::new();

    // `CalculateBody` liest ausschließlich JSON-Objekte; ein gültiges, aber
    // anderes JSON-Dokument ist damit ein Data-Fehler.
    let parsed: CalculateBody = match serde_json::from_slice(&body) {
        Ok(parsed) => parsed,
        Err(err) if err.classify() == serde_json::error::Category::Data => {
            return detail_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Der Request-Body muss ein JSON-Objekt sein.",
            );
        }
        Err(_) => {
            return detail_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Der Request-Body ist kein gültiges JSON.",
            );
        }
    };

    let Some(operand_a_value) = parsed.operand_a.as_ref() else {
        return detail_response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Pflichtfeld 'operand_a' fehlt.",
        );
    };
    let Some(operator_value) = parsed.operator.as_ref() else {
        return detail_response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Pflichtfeld 'operator' fehlt.",
        );
    };
    let Some(operand_b_value) = parsed.operand_b.as_ref() else {
        return detail_response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Pflichtfeld 'operand_b' fehlt.",
        );
    };

    let operator = match operator_value {
        JsonOperator::Str(symbol) if matches!(symbol.as_str(), "+" | "-" | "*" | "/") => {
            symbol.clone()
        }
        _ => {
            return detail_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                &CalcError::InvalidOperator.to_string(),
            );
        }
    };
    request_metrics.set_operator(&operator);

    let operand_a = match parse_operand(operand_a_value) {
        Ok(value) => value,
        Err(err) => {
            return detail_response(StatusCode::UNPROCESSABLE_ENTITY, &err.to_string());
        }
    };
    let operand_b = match parse_operand(operand_b_value) {
        Ok(value) => value,
        Err(err) => {
            return detail_response(StatusCode::UNPROCESSABLE_ENTITY, &err.to_string());
        }
    };

    if operator == "/" && operand_b.is_zero() {
        return detail_response(StatusCode::UNPROCESSABLE_ENTITY, DIVISION_BY_ZERO_MESSAGE);
    }

    let Some(backend_client) = &state.backend_client else {
        request_metrics.set_outcome(RequestOutcome::Error);
        return detail_response(StatusCode::SERVICE_UNAVAILABLE, SOAP_UNBOUND_DETAIL);
    };
    let Some(result_reader) = &state.result_reader else {
        request_metrics.set_outcome(RequestOutcome::Error);
        return detail_response(StatusCode::SERVICE_UNAVAILABLE, READER_UNBOUND_DETAIL);
    };

    let calculation_id = Uuid::new_v4().to_string();
    let request = SubmitCalculationRequest {
        calculation_id: calculation_id.clone(),
        operand_a: operand_a.to_canonical_string(),
        operator: operator.clone(),
        operand_b: operand_b.to_canonical_string(),
    };

    let backend_token = match authenticated {
        Some(authenticated) => {
            let Some(auth) = auth else {
                request_metrics.set_outcome(RequestOutcome::Error);
                return detail_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Der Auth-Zustand fehlt für den Token-Austausch.",
                );
            };
            match auth
                .oidc
                .exchange_for_backend(&authenticated.access_token)
                .await
            {
                Ok(token) => {
                    if let Err(err) =
                        validate_backend_token(&token, &authenticated.identity.sub, &auth.config)
                    {
                        request_metrics.set_outcome(RequestOutcome::Error);
                        return detail_response(
                            StatusCode::BAD_GATEWAY,
                            &format!(
                                "Der Token-Austausch mit dem Backend lieferte einen ungültigen Token: {err}"
                            ),
                        );
                    }
                    Some(token)
                }
                Err(err) => {
                    request_metrics.set_outcome(RequestOutcome::Error);
                    return detail_response(
                        StatusCode::BAD_GATEWAY,
                        &format!("Der Token-Austausch mit dem Backend ist fehlgeschlagen: {err}"),
                    );
                }
            }
        }
        None => None,
    };

    let submit_result = match backend_token.as_deref() {
        Some(token) => {
            backend_client
                .submit_authenticated(&request, traceparent.as_deref(), token)
                .await
        }
        None => {
            backend_client
                .submit(&request, traceparent.as_deref())
                .await
        }
    };

    match submit_result {
        Ok(()) => {}
        Err(BackendError::Rejected(text)) => {
            return detail_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                &format!("{SOAP_FAULT_PREFIX}{}", capped_soap_text(&text)),
            );
        }
        Err(BackendError::Transport(text)) => {
            request_metrics.set_outcome(RequestOutcome::Error);
            return detail_response(
                StatusCode::BAD_GATEWAY,
                &format!("{SOAP_TRANSPORT_PREFIX}{}", capped_soap_text(&text)),
            );
        }
    }

    let wait_started = Instant::now();
    let read_result = result_reader.read_result(&calculation_id).await;
    let mq_wait_ms = wait_started.elapsed().as_secs_f64() * 1000.0;
    telemetry::record_mq_wait(&operator, mq_wait_ms);

    match read_result {
        Ok(StreamOutcome::Result(stream)) => {
            request_metrics.set_outcome(RequestOutcome::Ok);
            let link = TraceParent::parse(&stream.traceparent)
                .map(|trace| SpanLink::from_traceparent(&trace));
            telemetry::record_result_consume_in_trace(
                &stream.calculation_id,
                &stream.result,
                mq_wait_ms,
                link,
                trace_parent.as_ref(),
            );
            let body = format!(
                "{{\"calculation_id\":{},\"operand_a\":{},\"operator\":{},\"operand_b\":{},\"result\":{},\"created_at\":{}}}",
                json_string(&stream.calculation_id),
                json_string(&stream.operand_a),
                json_string(&stream.operator),
                json_string(&stream.operand_b),
                json_string(&stream.result),
                json_string(&stream.created_at),
            );
            json_response(StatusCode::OK, body)
        }
        Ok(StreamOutcome::ErrorEvent) => {
            request_metrics.set_outcome(RequestOutcome::Error);
            detail_response(StatusCode::BAD_GATEWAY, BACKEND_ERROR_DETAIL)
        }
        Ok(StreamOutcome::PublicationErrorEvent) => {
            request_metrics.set_outcome(RequestOutcome::Error);
            detail_response(StatusCode::BAD_GATEWAY, PUBLISH_ERROR_DETAIL)
        }
        Ok(StreamOutcome::Timeout) => {
            request_metrics.set_outcome(RequestOutcome::Timeout);
            detail_response(StatusCode::GATEWAY_TIMEOUT, WAIT_TIMEOUT_DETAIL)
        }
        Err(_) => {
            request_metrics.set_outcome(RequestOutcome::Error);
            detail_response(StatusCode::BAD_GATEWAY, REDIS_DOWN_DETAIL)
        }
    }
}

/// Behandelt `GET /api/history`.
async fn history_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(reader) = &state.history_reader else {
        return detail_response(StatusCode::SERVICE_UNAVAILABLE, HISTORY_UNBOUND_DETAIL);
    };
    let trace_parent = headers
        .get("traceparent")
        .and_then(|value| value.to_str().ok())
        .and_then(TraceParent::parse);
    match reader.latest_with_trace(trace_parent.as_ref()).await {
        Ok(entries) => {
            let items: Vec<String> = entries.iter().map(entry_json).collect();
            json_response(
                StatusCode::OK,
                format!("{{\"items\":[{}]}}", items.join(",")),
            )
        }
        Err(err) => {
            eprintln!("Historienabruf fehlgeschlagen: {err}");
            detail_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "Der Verlauf ist derzeit nicht verfügbar.",
            )
        }
    }
}

/// Behandelt `GET /api/history` mit Session: eigene Eintraege (max. 10)
/// beziehungsweise Admin-Union (max. 30).
async fn history_authenticated(
    State(state): State<AppState>,
    Extension(authenticated): Extension<Authenticated>,
    headers: HeaderMap,
) -> Response {
    let Some(reader) = &state.history_reader else {
        return detail_response(StatusCode::SERVICE_UNAVAILABLE, HISTORY_UNBOUND_DETAIL);
    };
    let trace_parent = headers
        .get("traceparent")
        .and_then(|value| value.to_str().ok())
        .and_then(TraceParent::parse);
    let owner = HistoryOwner::new(
        &authenticated.identity.sub,
        authenticated.identity.is_admin(),
    );
    match reader.latest_for(&owner, trace_parent.as_ref()).await {
        Ok(entries) => {
            let items: Vec<String> = entries.iter().map(entry_json).collect();
            json_response(
                StatusCode::OK,
                format!("{{\"items\":[{}]}}", items.join(",")),
            )
        }
        Err(err) => {
            eprintln!("Historienabruf fehlgeschlagen: {err}");
            detail_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "Der Verlauf ist derzeit nicht verfügbar.",
            )
        }
    }
}

/// Behandelt `GET /api/results/{id}`.
///
/// Eigene Eintraege jeder Art sind lesbar; fremde `done`/`error` nur als
/// `admin`; fremde `timeout` nie. Jeder Fehlschlag ist einheitlich `404`
/// (docs/SPECS.md §15, FR-06).
async fn result_handler(
    State(state): State<AppState>,
    Extension(authenticated): Extension<Authenticated>,
    Path(id): Path<String>,
) -> Response {
    if Uuid::parse_str(&id).is_err() {
        return result_not_found();
    }
    let Some(reader) = &state.history_reader else {
        return detail_response(StatusCode::SERVICE_UNAVAILABLE, HISTORY_UNBOUND_DETAIL);
    };
    let owner = HistoryOwner::new(
        &authenticated.identity.sub,
        authenticated.identity.is_admin(),
    );
    match reader.find_result(&id, &owner).await {
        Ok(Some(entry)) => json_response(StatusCode::OK, entry_json(&entry)),
        Ok(None) => result_not_found(),
        Err(err) => {
            eprintln!("Einzelabruf fehlgeschlagen: {err}");
            detail_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "Der Einzelabruf ist derzeit nicht verfügbar.",
            )
        }
    }
}

/// Einheitliche `404`-Antwort ohne Existenz-Offenbarung.
fn result_not_found() -> Response {
    detail_response(StatusCode::NOT_FOUND, "Der Eintrag wurde nicht gefunden.")
}

/// Behandelt `GET /api/health`.
async fn health_handler(State(state): State<AppState>) -> Response {
    let (db_ok, mq_ok, collector_ok) = match &state.health {
        Some(health) => tokio::join!(health.db_ok(), health.redis_ok(), health.collector_ok()),
        None => (false, false, false),
    };

    let (accepted_spans, failed_spans, accepted_metric_points, accepted_log_records) =
        match &state.otel {
            Some(gateway) => (
                gateway.accepted_spans(),
                gateway.failed_spans(),
                gateway.accepted_metric_points(),
                gateway.accepted_log_records(),
            ),
            None => (0, 0, 0, 0),
        };

    let status = if db_ok && mq_ok && collector_ok {
        "ok"
    } else {
        "degraded"
    };
    let db = if db_ok { "ok" } else { "down" };
    let mq = if mq_ok { "ok" } else { "down" };
    let http_status = if db_ok && mq_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    let body = format!(
        "{{\"status\":{},\"db\":{},\"mq\":{},\"collector_healthy\":{},\"accepted_spans\":{},\"failed_spans\":{},\"accepted_metric_points\":{},\"accepted_log_records\":{}}}",
        json_string(status),
        json_string(db),
        json_string(mq),
        collector_ok,
        accepted_spans,
        failed_spans,
        accepted_metric_points,
        accepted_log_records,
    );
    json_response(http_status, body)
}

/// Behandelt `GET /healthz` (Liveness, keine Abhängigkeiten).
async fn healthz_handler() -> Response {
    json_response(StatusCode::OK, json!({ "status": "ok" }).to_string())
}

/// Behandelt `POST /otel/v1/traces`.
async fn otel_traces_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: OtlpBody,
) -> Response {
    otel_post(Signal::Traces, &state, &headers, &body.0).await
}

/// Behandelt `POST /otel/v1/metrics`.
async fn otel_metrics_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: OtlpBody,
) -> Response {
    otel_post(Signal::Metrics, &state, &headers, &body.0).await
}

/// Behandelt `POST /otel/v1/logs`.
async fn otel_logs_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: OtlpBody,
) -> Response {
    otel_post(Signal::Logs, &state, &headers, &body.0).await
}

/// Gemeinsame OTLP-Verarbeitung: Content-Type, Content-Length und Größenlimit
/// prüfen, dann unverändert an den Collector weiterleiten.
async fn otel_post(
    signal: Signal,
    state: &AppState,
    headers: &HeaderMap,
    body: &Bytes,
) -> Response {
    let Some(gateway) = &state.otel else {
        return detail_response(StatusCode::SERVICE_UNAVAILABLE, OTEL_UNBOUND_DETAIL);
    };

    let content_type = match headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
    {
        Some(value) => value.to_string(),
        None => {
            return detail_response(StatusCode::UNSUPPORTED_MEDIA_TYPE, OTLP_TYPE_DETAIL);
        }
    };

    let base = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if base != "application/json" && base != "application/x-protobuf" {
        return detail_response(StatusCode::UNSUPPORTED_MEDIA_TYPE, OTLP_TYPE_DETAIL);
    }

    if let Some(length) = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
    {
        if length.trim().parse::<u64>().is_err() {
            return detail_response(StatusCode::BAD_REQUEST, OTLP_LENGTH_DETAIL);
        }
    }

    if body.len() > OTLP_LIMIT_BYTES {
        return detail_response(StatusCode::PAYLOAD_TOO_LARGE, OTLP_LIMIT_DETAIL);
    }

    let authorization = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    match gateway
        .forward(signal, &content_type, body.as_ref(), authorization)
        .await
    {
        Ok(status) => status_response(status),
        Err(err) => detail_response(
            StatusCode::BAD_GATEWAY,
            &format!("{COLLECTOR_DOWN_PREFIX}{err}"),
        ),
    }
}

/// Serialisiert einen Verlaufseintrag in der Erfolgs-Feldreihenfolge.
fn entry_json(entry: &HistoryEntry) -> String {
    format!(
        "{{\"calculation_id\":{},\"operand_a\":{},\"operator\":{},\"operand_b\":{},\"result\":{},\"created_at\":{}}}",
        json_string(&entry.calculation_id),
        json_string(&entry.operand_a),
        json_string(&entry.operator),
        json_string(&entry.operand_b),
        json_string(&entry.result),
        json_string(&entry.created_at),
    )
}

/// Parst einen JSON-Operandenwert in einen `Decimal`.
fn parse_operand(operand: &JsonOperand) -> Result<Decimal, CalcError> {
    match operand {
        JsonOperand::Str(text) => Decimal::parse_operand(Operand::Text(text.as_str())),
        JsonOperand::Num(number) => {
            let text = number.to_string();
            Decimal::parse_operand(Operand::Text(&text))
        }
        JsonOperand::Bool => Err(CalcError::BoolOperand),
        JsonOperand::Null | JsonOperand::Array | JsonOperand::Object => {
            Err(CalcError::UnsupportedOperand)
        }
    }
}

/// Kürzt einen SOAP-Fehlertext UTF-8-sicher auf das Transportlimit.
fn capped_soap_text(text: &str) -> &str {
    crate::truncate_utf8(text, SOAP_ERROR_TEXT_LIMIT_BYTES)
}

/// Serialisiert einen dynamischen String als JSON-String-Literal.
fn json_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

/// Baut eine JSON-Antwort mit Content-Type `application/json`.
fn json_response(status: StatusCode, body: String) -> Response {
    let mut response = Response::new(Body::from(body));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}

/// Baut eine JSON-Fehlerantwort `{"detail":"…"}`.
fn detail_response(status: StatusCode, detail: &str) -> Response {
    json_response(status, json!({ "detail": detail }).to_string())
}

/// Baut eine Antwort mit dem übernommenen Upstream-Status (leerer Body).
fn status_response(status: u16) -> Response {
    let code = StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_GATEWAY);
    let mut response = Response::new(Body::empty());
    *response.status_mut() = code;
    response
}
