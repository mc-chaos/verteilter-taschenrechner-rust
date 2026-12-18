//! Leichtgewichtige Telemetrie des Backends (`calc_backend::telemetry`).
//!
//! Erfasst die in `docs/SPECS.md` §7 und `docs/observability.md` festgelegten
//! Anwendungsmetriken und Spans im Prozess: den Zähler
//! `calculator.backend.calculations` mit `operator` und `status`, das
//! Histogramm `calculator.backend.compute.duration` mit `operator` und den
//! Span `calculator.compute` mit `calculation.id` und `calculation.operator`.
//! Die Aufzeichnung ist Mutex-geschützt, weil mehrere Worker-Tasks
//! gleichzeitig schreiben.

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Instant;

use calc_core::otel::TraceParent;
use calc_core::otlp::{self, LogSeverity};
use calc_core::telemetry::{Histogram, RingBuffer};

pub use calc_core::telemetry::HistogramSnapshot;

/// Name des Backend-Zählers (`docs/SPECS.md` §7).
pub const CALCULATIONS_METRIC: &str = "calculator.backend.calculations";
/// Name des Backend-Histogramms der Berechnungsdauer.
pub const COMPUTE_DURATION_METRIC: &str = "calculator.backend.compute.duration";
/// Name des Backend-Spans der Berechnung.
pub const COMPUTE_SPAN: &str = "calculator.compute";

/// Obergrenzen der Dauer-Buckets in Millisekunden.
///
/// Dieselben Grenzen nutzt der spanmetrics-Connector des Collectors
/// (`services/otel/otel-collector-config.yaml`); alles oberhalb der höchsten
/// Grenze fällt in den offenen `+Inf`-Bucket. Die Grenzen sind je Metrik fest.
pub const COMPUTE_DURATION_BUCKETS_MS: &[f64] = &[
    1.0, 2.0, 5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2500.0, 5000.0, 10000.0,
];

/// Als Gauge exportierte Dauer-Perzentile: Quantil und Metrikname.
///
/// Die Werte werden aus den Buckets des In-Process-Histogramms geschätzt
/// (siehe [`percentile::percentile`]); ohne beobachtete Werte gibt es keinen
/// Datenpunkt.
pub const COMPUTE_DURATION_PERCENTILES: &[(f64, &str)] = &[
    (0.50, "calculator.backend.compute.duration.p50"),
    (0.95, "calculator.backend.compute.duration.p95"),
    (0.99, "calculator.backend.compute.duration.p99"),
];

/// Attributschlüssel des Rechenoperators.
pub const OPERATOR_ATTRIBUTE: &str = "operator";
/// Attributschlüssel des Zählerstatus.
pub const STATUS_ATTRIBUTE: &str = "status";
/// Attributschlüssel der Berechnungs-UUID.
pub const CALCULATION_ID_ATTRIBUTE: &str = "calculation.id";
/// Attributschlüssel des Operators im Berechnungs-Span.
pub const CALCULATION_OPERATOR_ATTRIBUTE: &str = "calculation.operator";

/// Statuswerte des Zählers `calculator.backend.calculations`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CalculationStatus {
    /// Berechnung, Persistenz und Publikation erfolgreich.
    Ok,
    /// Infrastrukturfehler (Store oder Publisher).
    Error,
    /// Fachlich abgelehnte Berechnung.
    Rejected,
}

impl CalculationStatus {
    /// Attributwert des Status.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Error => "error",
            Self::Rejected => "rejected",
        }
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
    /// Dauer in Millisekunden.
    pub duration_ms: f64,
}

/// Momentaufnahme aller Backend-Signale.
#[derive(Debug, Clone, PartialEq)]
pub struct TelemetrySnapshot {
    /// Zählerstände je (Operator, Status).
    pub calculations: BTreeMap<(String, CalculationStatus), u64>,
    /// Histogramme der Berechnungsdauer je Operator.
    pub compute_duration_ms: BTreeMap<String, HistogramSnapshot>,
    /// Aufgezeichnete `calculator.compute`-Spans (neueste zuletzt).
    pub compute_spans: Vec<SpanRecord>,
    /// Anzahl der wegen voller Pufferkapazität verworfenen Spans.
    pub dropped_spans: u64,
}

/// Begrenzter Span-Puffer dieses Dienstes.
type SpanBuffer = RingBuffer<SpanRecord, SPAN_BUFFER_CAPACITY>;

#[derive(Debug, Default)]
struct TelemetryState {
    calculations: BTreeMap<(String, CalculationStatus), u64>,
    compute_duration_ms: BTreeMap<String, Histogram>,
    compute_spans: SpanBuffer,
}

static STATE: LazyLock<Mutex<TelemetryState>> =
    LazyLock::new(|| Mutex::new(TelemetryState::default()));

/// Liefert den Telemetriezustand; ein vergifteter Mutex enthält weiterhin
/// gültige Daten und wird deshalb freigegeben statt die Aufzeichnung zu
/// verhindern.
fn state() -> std::sync::MutexGuard<'static, TelemetryState> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Erhöht den Zähler `calculator.backend.calculations` um eins.
pub fn record_calculation(operator: &str, status: CalculationStatus) {
    let mut state = state();
    *state
        .calculations
        .entry((operator.to_string(), status))
        .or_insert(0) += 1;
    drop(state);

    let attributes = [
        (OPERATOR_ATTRIBUTE, operator),
        (STATUS_ATTRIBUTE, status.as_str()),
    ];
    otlp::record_counter(
        CALCULATIONS_METRIC,
        "1",
        "Anzahl der Berechnungen",
        1,
        &attributes,
    );
    let severity = match status {
        CalculationStatus::Ok => LogSeverity::Info,
        CalculationStatus::Rejected => LogSeverity::Warn,
        CalculationStatus::Error => LogSeverity::Error,
    };
    otlp::emit_log(severity, "Berechnung beendet", &attributes);
}

/// Laufender `calculator.compute`-Span; zeichnet bei `Drop` Dauer und Span
/// auf, damit kein Pfad die Metrik vergessen kann.
pub struct ComputeSpan {
    start: Instant,
    calculation_id: String,
    operator: String,
    parent: Option<TraceParent>,
}

impl ComputeSpan {
    /// Startet den Span für eine validierte Berechnung ohne Parent.
    pub fn start(calculation_id: &str, operator: &str) -> Self {
        Self::start_in_trace(calculation_id, operator, None)
    }

    /// Startet den Span als Kind des übergebenen Trace-Kontexts.
    pub fn start_in_trace(
        calculation_id: &str,
        operator: &str,
        parent: Option<TraceParent>,
    ) -> Self {
        Self {
            start: Instant::now(),
            calculation_id: calculation_id.to_string(),
            operator: operator.to_string(),
            parent,
        }
    }
}

impl Drop for ComputeSpan {
    fn drop(&mut self) {
        let duration_ms = self.start.elapsed().as_secs_f64() * 1000.0;
        let attributes = vec![
            (CALCULATION_ID_ATTRIBUTE, self.calculation_id.clone()),
            (CALCULATION_OPERATOR_ATTRIBUTE, self.operator.clone()),
        ];
        let snapshot = {
            let mut state = state();
            let histogram = state
                .compute_duration_ms
                .entry(self.operator.clone())
                .or_default();
            histogram.record(duration_ms, COMPUTE_DURATION_BUCKETS_MS);
            let snapshot = histogram.snapshot();
            state.compute_spans.push(SpanRecord {
                name: COMPUTE_SPAN,
                attributes,
                duration_ms,
            });
            snapshot
        };

        otlp::record_histogram(
            COMPUTE_DURATION_METRIC,
            "ms",
            "Dauer der Berechnung",
            COMPUTE_DURATION_BUCKETS_MS,
            duration_ms,
            &[(OPERATOR_ATTRIBUTE, &self.operator)],
        );
        for &(quantile, name) in COMPUTE_DURATION_PERCENTILES {
            if let Some(value) = snapshot.percentile(COMPUTE_DURATION_BUCKETS_MS, quantile) {
                otlp::record_gauge(
                    name,
                    "ms",
                    "Perzentil der Berechnungsdauer",
                    value,
                    &[(OPERATOR_ATTRIBUTE, &self.operator)],
                );
            }
        }
        otlp::record_span(
            COMPUTE_SPAN,
            &[
                (CALCULATION_ID_ATTRIBUTE, &self.calculation_id),
                (CALCULATION_OPERATOR_ATTRIBUTE, &self.operator),
            ],
            &[],
            duration_ms,
            self.parent.as_ref(),
        );
    }
}

/// Momentaufnahme der bisher aufgezeichneten Backend-Signale.
pub fn snapshot() -> TelemetrySnapshot {
    let state = state();
    let (compute_spans, dropped_spans) = state.compute_spans.snapshot();
    TelemetrySnapshot {
        calculations: state.calculations.clone(),
        compute_duration_ms: state
            .compute_duration_ms
            .iter()
            .map(|(operator, histogram)| (operator.clone(), histogram.snapshot()))
            .collect(),
        compute_spans,
        dropped_spans,
    }
}
