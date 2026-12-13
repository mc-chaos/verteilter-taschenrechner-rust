//! Leichtgewichtige Telemetrie des Frontends (`calc_frontend::telemetry`).
//!
//! Erfasst die in `docs/SPECS.md` §7 und `docs/observability.md` festgelegten
//! Anwendungsmetriken und Spans im Prozess: den Zähler
//! `calculator.frontend.requests` mit `operator` und `outcome`, das
//! Histogramm `calculator.frontend.mq_wait.duration` mit `operator` und den
//! Span `frontend.result.consume` mit `calculation.id`, `calculation.result`
//! und Span-Link aus dem gespeicherten Backend-`traceparent`.

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use calc_core::otel::SpanLink;

/// Name des Frontend-Zählers (`docs/SPECS.md` §7).
pub const REQUESTS_METRIC: &str = "calculator.frontend.requests";
/// Name des Histogramms der Wartezeit auf das MQ-Ergebnis.
pub const MQ_WAIT_DURATION_METRIC: &str = "calculator.frontend.mq_wait.duration";
/// Name des Spans der Stream-Ergebnisabholung.
pub const RESULT_CONSUME_SPAN: &str = "frontend.result.consume";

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
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HistogramSnapshot {
    /// Anzahl aufgezeichneter Werte.
    pub count: u64,
    /// Summe aller Werte.
    pub sum_ms: f64,
    /// Kleinster Wert.
    pub min_ms: f64,
    /// Größter Wert.
    pub max_ms: f64,
}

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
    /// Aufgezeichnete `frontend.result.consume`-Spans.
    pub result_consume_spans: Vec<SpanRecord>,
}

#[derive(Debug, Default, Clone, Copy)]
struct Histogram {
    count: u64,
    sum_ms: f64,
    min_ms: f64,
    max_ms: f64,
}

impl Histogram {
    fn record(&mut self, value_ms: f64) {
        if self.count == 0 {
            self.min_ms = value_ms;
            self.max_ms = value_ms;
        } else {
            self.min_ms = self.min_ms.min(value_ms);
            self.max_ms = self.max_ms.max(value_ms);
        }
        self.count += 1;
        self.sum_ms += value_ms;
    }

    fn snapshot(self) -> HistogramSnapshot {
        HistogramSnapshot {
            count: self.count,
            sum_ms: self.sum_ms,
            min_ms: self.min_ms,
            max_ms: self.max_ms,
        }
    }
}

#[derive(Debug, Default)]
struct TelemetryState {
    requests: BTreeMap<(String, RequestOutcome), u64>,
    mq_wait_duration_ms: BTreeMap<String, Histogram>,
    result_consume_spans: Vec<SpanRecord>,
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
}

/// Zeichnet eine Wartezeit auf das MQ-Ergebnis in Millisekunden auf.
pub fn record_mq_wait(operator: &str, duration_ms: f64) {
    state()
        .mq_wait_duration_ms
        .entry(operator.to_string())
        .or_default()
        .record(duration_ms);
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
    let attributes = vec![
        (CALCULATION_ID_ATTRIBUTE, calculation_id.to_string()),
        (CALCULATION_RESULT_ATTRIBUTE, result.to_string()),
    ];
    state().result_consume_spans.push(SpanRecord {
        name: RESULT_CONSUME_SPAN,
        attributes,
        links: link.into_iter().collect(),
        duration_ms,
    });
}

/// Momentaufnahme der bisher aufgezeichneten Frontend-Signale.
pub fn snapshot() -> TelemetrySnapshot {
    let state = state();
    TelemetrySnapshot {
        requests: state.requests.clone(),
        mq_wait_duration_ms: state
            .mq_wait_duration_ms
            .iter()
            .map(|(operator, histogram)| (operator.clone(), histogram.snapshot()))
            .collect(),
        result_consume_spans: state.result_consume_spans.clone(),
    }
}
