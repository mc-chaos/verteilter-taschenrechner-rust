//! TASK-8 (M7): Abnahme der Observability-Signale.
//!
//! Devil-Auflage: Ein OTLP-Export gilt nur bei einer 2xx-Antwort des Collectors
//! als angenommen. Ein 4xx ist eine Abweisung und muss im Fehlerzähler
//! sichtbar sein, nicht in `accepted_*`.
//!
//! Zusätzlich werden die in docs/SPECS.md §7 festgelegten Signalnamen,
//! Attributschlüssel, nicht-leeren Attributwerte und Einheiten der
//! Backend-/Frontend-Telemetrie gegen den aktiven Code geprüft.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Request};
use axum::response::Response;
use calc_backend::telemetry::{
    CalculationStatus, ComputeSpan, CALCULATIONS_METRIC, CALCULATION_ID_ATTRIBUTE,
    CALCULATION_OPERATOR_ATTRIBUTE, COMPUTE_DURATION_METRIC, COMPUTE_SPAN, OPERATOR_ATTRIBUTE,
    STATUS_ATTRIBUTE,
};
use calc_core::otel::{SpanLink, TraceParent};
use calc_frontend::api::{router, AppState};
use calc_frontend::otel::OtelGateway;
use calc_frontend::ports::{ForwardError, HealthChecker, OtelForwarder, Signal};
use calc_frontend::telemetry::{
    self as frontend_telemetry, RequestOutcome, CALCULATION_ID_ATTRIBUTE as FE_CALCULATION_ID,
    CALCULATION_RESULT_ATTRIBUTE, MQ_WAIT_DURATION_METRIC, OPERATOR_ATTRIBUTE as FE_OPERATOR,
    OUTCOME_ATTRIBUTE, REQUESTS_METRIC, RESULT_CONSUME_SPAN,
};
use http_body_util::BodyExt;
use tower::ServiceExt;

const TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
const TRACE_ID: &str = "4bf92f3577b34da6a3ce929d0e0e4736";
const SPAN_ID: &str = "00f067aa0ba902b7";

// ---------------------------------------------------------------------
// Fakes für den OTLP-Gateway-Pfad
// ---------------------------------------------------------------------

struct FakeForwarder {
    status: u16,
}

#[async_trait]
impl OtelForwarder for FakeForwarder {
    async fn forward(
        &self,
        _signal: Signal,
        _content_type: &str,
        _body: &[u8],
    ) -> Result<u16, ForwardError> {
        Ok(self.status)
    }
}

struct FakeHealth;

#[async_trait]
impl HealthChecker for FakeHealth {
    async fn db_ok(&self) -> bool {
        true
    }
    async fn redis_ok(&self) -> bool {
        true
    }
    async fn collector_ok(&self) -> bool {
        true
    }
}

fn empty_state() -> AppState {
    AppState {
        backend_client: None,
        result_reader: None,
        history_reader: None,
        health: None,
        otel: None,
    }
}

fn gateway_state(status: u16) -> axum::Router {
    let forwarder = Arc::new(FakeForwarder { status });
    let gateway = Arc::new(OtelGateway::new(forwarder));
    let state = AppState {
        health: Some(Arc::new(FakeHealth)),
        otel: Some(gateway),
        ..empty_state()
    };
    router(state)
}

fn post_otel(path: &str, body: &[u8]) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_vec()))
        .unwrap()
}

async fn body_string(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Ganzzahl eines Health-Feldes aus dem rohen JSON-Vertrag (§3).
fn health_field(body: &str, name: &str) -> u64 {
    let needle = format!("\"{name}\":");
    let start = body
        .find(&needle)
        .unwrap_or_else(|| panic!("Health-Feld {name} fehlt: {body}"))
        + needle.len();
    body[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .unwrap_or_else(|_| panic!("Health-Feld {name} ist keine Ganzzahl: {body}"))
}

async fn health_of(app: axum::Router) -> String {
    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    body_string(response).await
}

// ---------------------------------------------------------------------
// OTLP-Gateway: nur 2xx gilt als angenommen
// ---------------------------------------------------------------------

/// Collector antwortet 200 → der Traces-Request ist angenommen, kein Fehler.
#[tokio::test(flavor = "multi_thread")]
async fn gateway_counts_2xx_traces_as_accepted() {
    let app = gateway_state(200);
    let response = app
        .clone()
        .oneshot(post_otel("/otel/v1/traces", b"{}"))
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);

    let health = health_of(app).await;
    assert_eq!(health_field(&health, "accepted_spans"), 1);
    assert_eq!(health_field(&health, "failed_spans"), 0);
}

/// Collector antwortet 400 → der Status wird übernommen, aber der Export ist
/// keine Annahme: `accepted_spans` bleibt 0, `failed_spans` zählt die
/// Abweisung.
#[tokio::test(flavor = "multi_thread")]
async fn gateway_does_not_count_4xx_traces_as_accepted() {
    let app = gateway_state(400);
    let response = app
        .clone()
        .oneshot(post_otel("/otel/v1/traces", b"{}"))
        .await
        .unwrap();
    assert_eq!(
        response.status().as_u16(),
        400,
        "der Collector-Status muss übernommen werden"
    );

    let health = health_of(app).await;
    assert_eq!(
        health_field(&health, "accepted_spans"),
        0,
        "ein 4xx ist kein angenommener Span"
    );
    assert_eq!(
        health_field(&health, "failed_spans"),
        1,
        "die Abweisung muss im Fehlerzähler sichtbar sein"
    );
}

/// Auch Metriken und Logs zählen bei 4xx nicht als angenommen.
#[tokio::test(flavor = "multi_thread")]
async fn gateway_does_not_count_4xx_metrics_or_logs_as_accepted() {
    for (path, counter) in [
        ("/otel/v1/metrics", "accepted_metric_points"),
        ("/otel/v1/logs", "accepted_log_records"),
    ] {
        let app = gateway_state(422);
        let response = app.clone().oneshot(post_otel(path, b"{}")).await.unwrap();
        assert_eq!(response.status().as_u16(), 422, "Status für {path}");

        let health = health_of(app).await;
        assert_eq!(
            health_field(&health, counter),
            0,
            "{counter} darf einen abgewiesenen Export nicht zählen"
        );
    }
}

// ---------------------------------------------------------------------
// Signalnamen, Attribute und Einheiten der Telemetrie
// ---------------------------------------------------------------------

/// Die Signalnamen und Attributschlüssel entsprechen docs/SPECS.md §7.
#[test]
fn telemetry_names_and_attribute_keys_match_the_contract() {
    assert_eq!(CALCULATIONS_METRIC, "calculator.backend.calculations");
    assert_eq!(
        COMPUTE_DURATION_METRIC,
        "calculator.backend.compute.duration"
    );
    assert_eq!(COMPUTE_SPAN, "calculator.compute");
    assert_eq!(OPERATOR_ATTRIBUTE, "operator");
    assert_eq!(STATUS_ATTRIBUTE, "status");
    assert_eq!(CALCULATION_ID_ATTRIBUTE, "calculation.id");
    assert_eq!(CALCULATION_OPERATOR_ATTRIBUTE, "calculation.operator");

    assert_eq!(REQUESTS_METRIC, "calculator.frontend.requests");
    assert_eq!(
        MQ_WAIT_DURATION_METRIC,
        "calculator.frontend.mq_wait.duration"
    );
    assert_eq!(RESULT_CONSUME_SPAN, "frontend.result.consume");
    assert_eq!(FE_OPERATOR, "operator");
    assert_eq!(OUTCOME_ATTRIBUTE, "outcome");
    assert_eq!(FE_CALCULATION_ID, "calculation.id");
    assert_eq!(CALCULATION_RESULT_ATTRIBUTE, "calculation.result");
}

/// Alle Status- und Outcome-Werte aus §7 sind abbildbar.
#[test]
fn telemetry_status_and_outcome_values_match_the_contract() {
    let statuses = [
        CalculationStatus::Ok,
        CalculationStatus::Error,
        CalculationStatus::Rejected,
    ]
    .map(CalculationStatus::as_str);
    assert_eq!(statuses, ["ok", "error", "rejected"]);

    let outcomes = [
        RequestOutcome::Ok,
        RequestOutcome::Error,
        RequestOutcome::Rejected,
        RequestOutcome::Timeout,
    ]
    .map(RequestOutcome::as_str);
    assert_eq!(outcomes, ["ok", "error", "rejected", "timeout"]);
}

/// Der `calculator.compute`-Span trägt `calculation.id` und
/// `calculation.operator` mit nicht-leeren Werten; die Dauer ist in
/// Millisekunden (mindestens die geschlafene Zeit, nicht Sekunden).
#[test]
fn compute_span_attributes_are_complete_and_duration_is_in_milliseconds() {
    let id = "m7-observability-ms";
    let operator = "m7-ms-operator";

    {
        let _span = ComputeSpan::start(id, operator);
        std::thread::sleep(Duration::from_millis(20));
    }

    let snapshot = calc_backend::telemetry::snapshot();
    let span = snapshot
        .compute_spans
        .iter()
        .find(|span| {
            span.attributes
                .iter()
                .any(|(key, value)| *key == CALCULATION_ID_ATTRIBUTE && value == id)
        })
        .expect("calculator.compute-Span wurde nicht aufgezeichnet");

    assert_eq!(span.name, COMPUTE_SPAN);
    assert_eq!(span.attributes.len(), 2, "genau die zwei Vertragsattribute");
    for (key, value) in &span.attributes {
        assert!(!value.is_empty(), "Attribut {key} ist leer");
    }
    assert!(span
        .attributes
        .iter()
        .any(|(key, value)| *key == CALCULATION_ID_ATTRIBUTE && value == id));
    assert!(span
        .attributes
        .iter()
        .any(|(key, value)| *key == CALCULATION_OPERATOR_ATTRIBUTE && value == operator));
    assert!(
        span.duration_ms >= 20.0,
        "Dauer muss in Millisekunden vorliegen (>= 20), war {}",
        span.duration_ms
    );
    assert!(
        span.duration_ms < 5_000.0,
        "Dauer ist unplausibel ({} ms)",
        span.duration_ms
    );

    let histogram = snapshot
        .compute_duration_ms
        .get(operator)
        .expect("Histogramm calculator.backend.compute.duration fehlt");
    assert_eq!(histogram.count, 1);
    assert!(
        histogram.sum_ms >= 20.0,
        "Histogrammsumme muss in Millisekunden geführt werden, war {}",
        histogram.sum_ms
    );
}

/// Der Backend-Counter führt Operator und Status als Dimension.
#[test]
fn backend_calculation_counter_keeps_operator_and_status() {
    let operator = "m7-counter-operator";
    calc_backend::telemetry::record_calculation(operator, CalculationStatus::Rejected);

    let snapshot = calc_backend::telemetry::snapshot();
    let count = snapshot
        .calculations
        .get(&(operator.to_string(), CalculationStatus::Rejected))
        .copied()
        .unwrap_or(0);
    assert_eq!(count, 1, "Counter muss je (operator, status) zählen");
}

/// Der `frontend.result.consume`-Span trägt `calculation.id`,
/// `calculation.result` und den Span-Link aus dem gespeicherten
/// Backend-`traceparent`; alle Attributwerte sind nicht leer.
#[test]
fn consume_span_carries_attributes_and_span_link() {
    let id = "m7-consume-span";
    let trace_parent = TraceParent::parse(TRACEPARENT).expect("Test-traceparent ist gültig");
    let link = SpanLink::from_traceparent(&trace_parent);

    frontend_telemetry::record_result_consume(id, "0.3", 5.0, Some(link));

    let snapshot = frontend_telemetry::snapshot();
    let span = snapshot
        .result_consume_spans
        .iter()
        .find(|span| {
            span.attributes
                .iter()
                .any(|(key, value)| *key == FE_CALCULATION_ID && value == id)
        })
        .expect("frontend.result.consume-Span wurde nicht aufgezeichnet");

    assert_eq!(span.name, RESULT_CONSUME_SPAN);
    assert_eq!(span.attributes.len(), 2, "genau die zwei Vertragsattribute");
    for (key, value) in &span.attributes {
        assert!(!value.is_empty(), "Attribut {key} ist leer");
    }
    assert!(span
        .attributes
        .iter()
        .any(|(key, value)| *key == CALCULATION_RESULT_ATTRIBUTE && value == "0.3"));

    assert_eq!(span.links.len(), 1, "Span-Link aus dem traceparent fehlt");
    assert_eq!(span.links[0].trace_id(), TRACE_ID);
    assert_eq!(span.links[0].span_id(), SPAN_ID);
}

/// Der Frontend-Counter und das MQ-Wartezeit-Histogramm führen ihre
/// Dimensionen und Millisekunden-Werte.
#[test]
fn frontend_request_counter_and_mq_wait_histogram_keep_dimensions() {
    let operator = "m7-frontend-operator";
    frontend_telemetry::record_request(operator, RequestOutcome::Timeout);
    frontend_telemetry::record_mq_wait(operator, 12.5);

    let snapshot = frontend_telemetry::snapshot();
    let count = snapshot
        .requests
        .get(&(operator.to_string(), RequestOutcome::Timeout))
        .copied()
        .unwrap_or(0);
    assert_eq!(count, 1, "Counter muss je (operator, outcome) zählen");

    let histogram = snapshot
        .mq_wait_duration_ms
        .get(operator)
        .expect("Histogramm calculator.frontend.mq_wait.duration fehlt");
    assert_eq!(histogram.count, 1);
    assert_eq!(
        histogram.sum_ms, 12.5,
        "Wartezeit wird in Millisekunden geführt"
    );
}

// ---------------------------------------------------------------------
// Regression (Review-Blocker): Span-Puffer sind begrenzt
// ---------------------------------------------------------------------

/// Index eines eigenen Spans, falls `key` den erwarteten Präfix trägt.
fn recorded_index(attributes: &[(&'static str, String)], key: &str, prefix: &str) -> Option<usize> {
    attributes
        .iter()
        .find(|(name, _)| *name == key)
        .and_then(|(_, value)| value.strip_prefix(prefix))
        .and_then(|value| value.parse().ok())
}

/// Ohne eine Kapazität zu raten, belegt der Test die öffentliche Semantik:
/// Der Span-Puffer ist auf `SPAN_BUFFER_CAPACITY` begrenzt, wächst nach
/// deutlich mehr Aufzeichnungen nicht weiter und zählt verworfene Spans in
/// `dropped_spans`.
#[test]
fn backend_span_buffer_is_bounded_and_discarded_spans_are_countable() {
    use calc_backend::telemetry::{snapshot, SPAN_BUFFER_CAPACITY};

    let batch = SPAN_BUFFER_CAPACITY * 10;
    let prefix = "m7-bounded-backend-";
    let operator = "m7-bounded-operator";

    for index in 0..batch {
        drop(ComputeSpan::start(&format!("{prefix}{index}"), operator));
    }
    let first = snapshot().compute_spans.len();

    for index in batch..2 * batch {
        drop(ComputeSpan::start(&format!("{prefix}{index}"), operator));
    }
    let second = snapshot();

    assert!(
        first <= SPAN_BUFFER_CAPACITY,
        "Span-Puffer überschreitet die Kapazität: {first} > {SPAN_BUFFER_CAPACITY}"
    );
    assert!(
        first < batch,
        "Span-Puffer wächst linear: {first} Einträge nach {batch} Aufzeichnungen"
    );
    assert_eq!(
        second.compute_spans.len(),
        first,
        "Span-Puffer hat keine feste Obergrenze: {} -> {}",
        first,
        second.compute_spans.len()
    );

    let retained = second
        .compute_spans
        .iter()
        .filter(|span| recorded_index(&span.attributes, CALCULATION_ID_ATTRIBUTE, prefix).is_some())
        .count();
    let discarded = (2 * batch - retained) as u64;
    assert!(discarded > 0, "kein Span wurde verworfen");
    assert!(
        second.dropped_spans >= discarded,
        "dropped_spans zählt nicht alle verworfenen Spans: {} < {discarded}",
        second.dropped_spans
    );
}

/// Dasselbe für den Frontend-Puffer der Consume-Spans.
#[test]
fn frontend_span_buffer_is_bounded_and_discarded_spans_are_countable() {
    use calc_frontend::telemetry::{snapshot, SPAN_BUFFER_CAPACITY};

    let batch = SPAN_BUFFER_CAPACITY * 10;
    let prefix = "m7-bounded-consume-";

    for index in 0..batch {
        frontend_telemetry::record_result_consume(&format!("{prefix}{index}"), "0", 0.0, None);
    }
    let first = snapshot().result_consume_spans.len();

    for index in batch..2 * batch {
        frontend_telemetry::record_result_consume(&format!("{prefix}{index}"), "0", 0.0, None);
    }
    let second = snapshot();

    assert!(
        first <= SPAN_BUFFER_CAPACITY,
        "Span-Puffer überschreitet die Kapazität: {first} > {SPAN_BUFFER_CAPACITY}"
    );
    assert!(
        first < batch,
        "Span-Puffer wächst linear: {first} Einträge nach {batch} Aufzeichnungen"
    );
    assert_eq!(
        second.result_consume_spans.len(),
        first,
        "Span-Puffer hat keine feste Obergrenze: {} -> {}",
        first,
        second.result_consume_spans.len()
    );

    let retained = second
        .result_consume_spans
        .iter()
        .filter(|span| recorded_index(&span.attributes, FE_CALCULATION_ID, prefix).is_some())
        .count();
    let discarded = (2 * batch - retained) as u64;
    assert!(discarded > 0, "kein Span wurde verworfen");
    assert!(
        second.dropped_spans >= discarded,
        "dropped_spans zählt nicht alle verworfenen Spans: {} < {discarded}",
        second.dropped_spans
    );
}
