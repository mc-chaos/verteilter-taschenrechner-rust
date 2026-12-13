//! Leichtgewichtige Telemetrie des Frontends (`calc_frontend::telemetry`).
//!
//! Erfasst die in `docs/SPECS.md` §7 und `docs/observability.md` festgelegten
//! Anwendungsmetriken und Spans im Prozess: den Zähler
//! `calculator.frontend.requests` mit `operator` und `outcome`, das
//! Histogramm `calculator.frontend.mq_wait.duration` mit `operator` und den
//! Span `frontend.result.consume` mit `calculation.id`, `calculation.result`
//! und Span-Link aus dem gespeicherten Backend-`traceparent`.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{LazyLock, Mutex, PoisonError};

use calc_core::otel::{SpanLink, TraceParent};
use calc_core::otlp::{self, LogSeverity};
use calc_core::percentile;

/// Name des Frontend-Zählers (`docs/SPECS.md` §7).
pub const REQUESTS_METRIC: &str = "calculator.frontend.requests";
/// Name des Histogramms der Wartezeit auf das MQ-Ergebnis.
pub const MQ_WAIT_DURATION_METRIC: &str = "calculator.frontend.mq_wait.duration";
/// Name des Spans der Stream-Ergebnisabholung.
pub const RESULT_CONSUME_SPAN: &str = "frontend.result.consume";

/// Obergrenzen der Wartezeit-Buckets in Millisekunden.
///
/// Dieselben Grenzen nutzt der spanmetrics-Connector des Collectors
/// (`services/otel/otel-collector-config.yaml`); alles oberhalb der höchsten
/// Grenze fällt in den offenen `+Inf`-Bucket. Die Grenzen sind je Metrik fest.
pub const MQ_WAIT_DURATION_BUCKETS_MS: &[f64] = &[
    1.0, 2.0, 5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2500.0, 5000.0, 10000.0,
];

/// Als Gauge exportierte Wartezeit-Perzentile: Quantil und Metrikname.
///
/// Die Werte werden aus den Buckets des In-Process-Histogramms geschätzt
/// (siehe [`percentile::percentile`]); ohne beobachtete Werte gibt es keinen
/// Datenpunkt.
pub const MQ_WAIT_DURATION_PERCENTILES: &[(f64, &str)] = &[
    (0.50, "calculator.frontend.mq_wait.duration.p50"),
    (0.95, "calculator.frontend.mq_wait.duration.p95"),
    (0.99, "calculator.frontend.mq_wait.duration.p99"),
];

/// Attributschlüssel des Rechenoperators.
pub const OPERATOR_ATTRIBUTE: &str = "operator";
/// Attributschlüssel des Ergebnisses einer Anfrage.
pub const OUTCOME_ATTRIBUTE: &str = "outcome";
/// Attributschlüssel der Berechnungs-UUID.
pub const CALCULATION_ID_ATTRIBUTE: &str = "calculation.id";
/// Attributschlüssel des Berechnungsergebnisses.
pub const CALCULATION_RESULT_ATTRIBUTE: &str = "calculation.result";
/// Operatorwert für Anfragen, die vor der Operatorprüfung abgelehnt wurden.
pub const OPERATOR_UNKNOWN: &str = "unknown";

/// Ergebniswerte des Zählers `calculator.frontend.requests`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RequestOutcome {
    /// Ergebnis erfolgreich gelesen.
    Ok,
    /// Infrastruktur- oder Backend-Fehler.
    Error,
    /// Anfrage vor dem Rechnen abgelehnt.
    Rejected,
    /// Zeitüberschreitung beim Warten auf das Ergebnis.
    Timeout,
}

impl RequestOutcome {
    /// Attributwert des Ergebnisses.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Error => "error",
            Self::Rejected => "rejected",
            Self::Timeout => "timeout",
        }
    }
}

/// Momentaufnahme eines Histogramms in Millisekunden.
#[derive(Debug, Clone, PartialEq)]
pub struct HistogramSnapshot {
    /// Anzahl aufgezeichneter Werte.
    pub count: u64,
    /// Summe aller Werte.
    pub sum_ms: f64,
    /// Kleinster Wert.
    pub min_ms: f64,
    /// Größter Wert.
    pub max_ms: f64,
    /// Zählungen je Bucket: Index `i` zählt die Werte bis zur Grenze `i` der
    /// Bucket-Definition, der letzte Eintrag die Werte darüber.
    pub buckets: Vec<u64>,
}

impl HistogramSnapshot {
    /// Schätzt ein Perzentil aus den Bucket-Zählungen (lineare Interpolation
    /// innerhalb des getroffenen Buckets); ohne Werte `None`.
    pub fn percentile(&self, boundaries: &[f64], quantile: f64) -> Option<f64> {
        percentile::percentile(
            boundaries,
            &self.buckets,
            self.min_ms,
            self.max_ms,
            quantile,
        )
    }
}

/// Maximale Anzahl aufbewahrter Spans je Signal.
///
/// Der Puffer ist begrenzt, damit ein Dienst ohne Abnehmer von
/// `snapshot()` nicht unbegrenzt Speicher belegt. Ist die Kapazität erreicht,
/// wird der älteste Span verworfen und in `dropped_spans` gezählt.
pub const SPAN_BUFFER_CAPACITY: usize = 1024;

/// Ein aufgezeichneter Span.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanRecord {
    /// Span-Name.
    pub name: &'static str,
    /// Attribute als Schlüssel-/Wertpaare.
    pub attributes: Vec<(&'static str, String)>,
    /// Span-Links zu korrelierten Kontexten.
    pub links: Vec<SpanLink>,
    /// Dauer in Millisekunden.
    pub duration_ms: f64,
}

/// Momentaufnahme aller Frontend-Signale.
#[derive(Debug, Clone, PartialEq)]
pub struct TelemetrySnapshot {
    /// Zählerstände je (Operator, Ergebnis).
    pub requests: BTreeMap<(String, RequestOutcome), u64>,
    /// Histogramme der MQ-Wartezeit je Operator.
    pub mq_wait_duration_ms: BTreeMap<String, HistogramSnapshot>,
    /// Aufgezeichnete `frontend.result.consume`-Spans (neueste zuletzt).
    pub result_consume_spans: Vec<SpanRecord>,
    /// Anzahl der wegen voller Pufferkapazität verworfenen Spans.
    pub dropped_spans: u64,
}

#[derive(Debug, Clone, Default)]
struct Histogram {
    count: u64,
    sum_ms: f64,
    min_ms: f64,
    max_ms: f64,
    bucket_counts: Vec<u64>,
}

impl Histogram {
    fn record(&mut self, value_ms: f64, boundaries: &[f64]) {
        if self.count == 0 {
            self.min_ms = value_ms;
            self.max_ms = value_ms;
        } else {
            self.min_ms = self.min_ms.min(value_ms);
            self.max_ms = self.max_ms.max(value_ms);
        }
        self.count += 1;
        self.sum_ms += value_ms;

        let needed = boundaries.len() + 1;
        if self.bucket_counts.len() < needed {
            self.bucket_counts.resize(needed, 0);
        }
        let index = boundaries
            .iter()
            .position(|&boundary| value_ms <= boundary)
            .unwrap_or(boundaries.len());
        self.bucket_counts[index] += 1;
    }

    fn snapshot(&self) -> HistogramSnapshot {
        HistogramSnapshot {
            count: self.count,
            sum_ms: self.sum_ms,
            min_ms: self.min_ms,
            max_ms: self.max_ms,
            buckets: self.bucket_counts.clone(),
        }
    }
}

#[derive(Debug, Default)]
struct SpanBuffer {
    spans: VecDeque<SpanRecord>,
    dropped: u64,
}

impl SpanBuffer {
    /// Nimmt einen Span auf; bei voller Kapazität fällt der älteste heraus.
    fn push(&mut self, span: SpanRecord) {
        if self.spans.len() == SPAN_BUFFER_CAPACITY {
            self.spans.pop_front();
            self.dropped += 1;
        }
        self.spans.push_back(span);
    }

    fn snapshot(&self) -> (Vec<SpanRecord>, u64) {
        (self.spans.iter().cloned().collect(), self.dropped)
    }
}

#[derive(Debug, Default)]
struct TelemetryState {
    requests: BTreeMap<(String, RequestOutcome), u64>,
    mq_wait_duration_ms: BTreeMap<String, Histogram>,
    result_consume_spans: SpanBuffer,
}

static STATE: LazyLock<Mutex<TelemetryState>> =
    LazyLock::new(|| Mutex::new(TelemetryState::default()));

/// Liefert den Telemetriezustand; ein vergifteter Mutex enthält weiterhin
/// gültige Daten und wird deshalb freigegeben statt die Aufzeichnung zu
/// verhindern.
fn state() -> std::sync::MutexGuard<'static, TelemetryState> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Erhöht den Zähler `calculator.frontend.requests` um eins.
pub fn record_request(operator: &str, outcome: RequestOutcome) {
    let mut state = state();
    *state
        .requests
        .entry((operator.to_string(), outcome))
        .or_insert(0) += 1;
    drop(state);

    let attributes = [
        (OPERATOR_ATTRIBUTE, operator),
        (OUTCOME_ATTRIBUTE, outcome.as_str()),
    ];
    otlp::record_counter(
        REQUESTS_METRIC,
        "1",
        "Anzahl der Frontend-Anfragen",
        1,
        &attributes,
    );
    let severity = match outcome {
        RequestOutcome::Ok => LogSeverity::Info,
        RequestOutcome::Rejected => LogSeverity::Warn,
        RequestOutcome::Error | RequestOutcome::Timeout => LogSeverity::Error,
    };
    otlp::emit_log(severity, "Frontend-Anfrage beendet", &attributes);
}

/// Zeichnet eine Wartezeit auf das MQ-Ergebnis in Millisekunden auf.
pub fn record_mq_wait(operator: &str, duration_ms: f64) {
    let snapshot = {
        let mut state = state();
        let histogram = state
            .mq_wait_duration_ms
            .entry(operator.to_string())
            .or_default();
        histogram.record(duration_ms, MQ_WAIT_DURATION_BUCKETS_MS);
        histogram.snapshot()
    };
    otlp::record_histogram(
        MQ_WAIT_DURATION_METRIC,
        "ms",
        "Wartezeit auf das MQ-Ergebnis",
        MQ_WAIT_DURATION_BUCKETS_MS,
        duration_ms,
        &[(OPERATOR_ATTRIBUTE, operator)],
    );
    for &(quantile, name) in MQ_WAIT_DURATION_PERCENTILES {
        if let Some(value) = snapshot.percentile(MQ_WAIT_DURATION_BUCKETS_MS, quantile) {
            otlp::record_gauge(
                name,
                "ms",
                "Perzentil der MQ-Wartezeit",
                value,
                &[(OPERATOR_ATTRIBUTE, operator)],
            );
        }
    }
}

/// Zeichnet den Span `frontend.result.consume` auf.
///
/// `link` verbindet den Span mit dem gespeicherten Backend-`traceparent`;
/// fehlt ein gültiger Kontext, bleibt die Link-Liste leer.
pub fn record_result_consume(
    calculation_id: &str,
    result: &str,
    duration_ms: f64,
    link: Option<SpanLink>,
) {
    record_result_consume_in_trace(calculation_id, result, duration_ms, link, None);
}

/// Wie [`record_result_consume`], aber als Kind des übergebenen
/// Trace-Kontexts, damit der Consume-Span in derselben Trace liegt.
pub fn record_result_consume_in_trace(
    calculation_id: &str,
    result: &str,
    duration_ms: f64,
    link: Option<SpanLink>,
    parent: Option<&TraceParent>,
) {
    let attributes = vec![
        (CALCULATION_ID_ATTRIBUTE, calculation_id.to_string()),
        (CALCULATION_RESULT_ATTRIBUTE, result.to_string()),
    ];
    let links: Vec<SpanLink> = link.into_iter().collect();
    state().result_consume_spans.push(SpanRecord {
        name: RESULT_CONSUME_SPAN,
        attributes,
        links: links.clone(),
        duration_ms,
    });

    let attributes = [
        (CALCULATION_ID_ATTRIBUTE, calculation_id),
        (CALCULATION_RESULT_ATTRIBUTE, result),
    ];
    otlp::record_span(
        RESULT_CONSUME_SPAN,
        &attributes,
        &links,
        duration_ms,
        parent,
    );
    otlp::emit_log(
        LogSeverity::Info,
        "Berechnungsergebnis gelesen",
        &attributes,
    );
}

/// Momentaufnahme der bisher aufgezeichneten Frontend-Signale.
pub fn snapshot() -> TelemetrySnapshot {
    let state = state();
    let (result_consume_spans, dropped_spans) = state.result_consume_spans.snapshot();
    TelemetrySnapshot {
        requests: state.requests.clone(),
        mq_wait_duration_ms: state
            .mq_wait_duration_ms
            .iter()
            .map(|(operator, histogram)| (operator.clone(), histogram.snapshot()))
            .collect(),
        result_consume_spans,
        dropped_spans,
    }
}
