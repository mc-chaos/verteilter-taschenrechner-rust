//! OTLP-Export der Rust-Telemetrie (`calc_core::otlp`).
//!
//! Baut je Dienst einen OpenTelemetry-SDK-Exportweg für Traces, Metriken und
//! Logs zum Collector (`OTEL_EXPORTER_OTLP_ENDPOINT`, Standard
//! `http://otel-collector:4317`, OTLP/gRPC) auf. Die Aufzeichnung im Prozess
//! (`telemetry.rs`, `snapshot()`) bleibt bestehen; dieser Modul ergänzt den
//! Export.
//!
//! Fehler werden nicht verschluckt: Die Exporter sind mit einer meldenden
//! Hülle umgeben, die jeden fehlgeschlagenen Export mit Signal und Anzahl auf
//! `stderr` ausweist. Ein nicht erreichbarer Collector beendet den Dienst
//! nicht; der Export scheitert sichtbar und der Dienst läuft weiter.

use std::collections::HashMap;
use std::env;
use std::fmt;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, SystemTime};

use opentelemetry::global;
use opentelemetry::logs::{AnyValue, LogRecord as _, Logger as _, LoggerProvider as _, Severity};
use opentelemetry::metrics::{Counter, Gauge, Histogram, Meter, MeterProvider as _};
use opentelemetry::trace::{
    Link, Span as _, SpanBuilder, SpanContext, SpanId, SpanKind, TraceContextExt, TraceFlags,
    TraceId, TraceState, TracerProvider as _,
};
use opentelemetry::{Context, KeyValue};
use opentelemetry_otlp::tonic_types::metadata::MetadataMap;
use opentelemetry_otlp::{WithExportConfig, WithTonicConfig};
use opentelemetry_sdk::error::OTelSdkResult;
use opentelemetry_sdk::logs::{LogBatch, LogExporter, SdkLogger, SdkLoggerProvider};
use opentelemetry_sdk::metrics::data::ResourceMetrics;
use opentelemetry_sdk::metrics::exporter::PushMetricExporter;
use opentelemetry_sdk::metrics::{PeriodicReader, SdkMeterProvider, Temporality};
use opentelemetry_sdk::trace::{SdkTracer, SdkTracerProvider, SpanData, SpanExporter};
use opentelemetry_sdk::Resource;

/// Umgebungsvariable des Collector-Endpunkts (OTLP/gRPC).
pub const ENDPOINT_ENV: &str = "OTEL_EXPORTER_OTLP_ENDPOINT";
/// Umgebungsvariable des Dienstnamens als Ressourcenattribut.
pub const SERVICE_NAME_ENV: &str = "OTEL_SERVICE_NAME";
/// Standard-Endpunkt des Collectors im Compose-Netz.
pub const DEFAULT_ENDPOINT: &str = "http://otel-collector:4317";
/// Intervall des Metrik-Exports.
pub const METRIC_EXPORT_INTERVAL: Duration = Duration::from_secs(10);

/// Konfiguration des OTLP-Exports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportConfig {
    /// Dienstname (`service.name`).
    pub service_name: String,
    /// Collector-Endpunkt (OTLP/gRPC).
    pub endpoint: String,
}

impl ExportConfig {
    /// Liest die Konfiguration aus `OTEL_SERVICE_NAME` und
    /// `OTEL_EXPORTER_OTLP_ENDPOINT`; fehlende Werte fallen auf den
    /// übergebenen Dienstnamen beziehungsweise [`DEFAULT_ENDPOINT`] zurück.
    pub fn from_env(default_service_name: &str) -> Self {
        Self {
            service_name: env::var(SERVICE_NAME_ENV)
                .unwrap_or_else(|_| default_service_name.to_string()),
            endpoint: env::var(ENDPOINT_ENV).unwrap_or_else(|_| DEFAULT_ENDPOINT.to_string()),
        }
    }
}

/// Ein Collector-Bearer-Token mit seinem Ablaufzeitpunkt.
///
/// Der Ablauf ist Teil des Werts: Ein Token ohne Ablauf könnte unbemerkt
/// weiterverwendet werden, obwohl der Collector ihn längst verwirft.
#[derive(Clone, PartialEq, Eq)]
pub struct BearerToken {
    value: String,
    expires_at: SystemTime,
}

impl BearerToken {
    /// Legt einen Token mit Ablaufzeitpunkt an.
    pub fn new(value: impl Into<String>, expires_at: SystemTime) -> Self {
        Self {
            value: value.into(),
            expires_at,
        }
    }

    /// Der Token-Wert ohne `Bearer `-Präfix.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Zeitpunkt, ab dem der Collector den Token verwirft.
    pub fn expires_at(&self) -> SystemTime {
        self.expires_at
    }
}

impl fmt::Debug for BearerToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Der Token selbst ist ein Geheimnis und erscheint nie im Log.
        f.debug_struct("BearerToken")
            .field("value", &"<redacted>")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Quelle für Collector-Bearer-Tokens (z. B. der OIDC-Token-Endpunkt).
pub trait TokenSource {
    /// Holt einen frischen Token; der Fehlertext ist für das Log gedacht.
    fn fetch(&self) -> Result<BearerToken, String>;
}

/// Token-Provider mit Ablauf-Cache.
///
/// Der erste Abruf passiert lazy beim ersten [`Self::bearer_at`]. Danach wird
/// der Token bis kurz vor Ablauf wiederverwendet. Ein abgelaufener Token wird
/// nie zurückgegeben, auch wenn die Erneuerung scheitert.
pub struct CachedTokenProvider<S> {
    source: S,
    refresh_skew: Duration,
    cached: Mutex<Option<BearerToken>>,
}

impl<S> CachedTokenProvider<S> {
    /// Legt einen Provider an, der `refresh_skew` vor Ablauf erneuert.
    pub fn with_refresh_skew(source: S, refresh_skew: Duration) -> Self {
        Self {
            source,
            refresh_skew,
            cached: Mutex::new(None),
        }
    }
}

impl<S: TokenSource> CachedTokenProvider<S> {
    /// Liefert den Token für den Zeitpunkt `now`.
    ///
    /// `None` heißt: Es gibt keinen gültigen Token. Ein abgelaufener Token
    /// wird dabei bewusst nicht als Notlösung zurückgegeben.
    pub fn bearer_at(&self, now: SystemTime) -> Option<String> {
        let mut cached = self.cached.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(token) = cached.as_ref() {
            let renew_at = token
                .expires_at
                .checked_sub(self.refresh_skew)
                .unwrap_or(token.expires_at);
            if now < renew_at {
                return Some(token.value.clone());
            }
        }
        match self.source.fetch() {
            Ok(token) => {
                let value = token.value.clone();
                *cached = Some(token);
                Some(value)
            }
            Err(err) => {
                // Sichtbar melden, aber nie einen abgelaufenen Token anbieten.
                eprintln!("Collector-Token konnte nicht erneuert werden: {err}");
                match cached.as_ref() {
                    Some(token) if now < token.expires_at => Some(token.value.clone()),
                    _ => None,
                }
            }
        }
    }
}

/// Fehler beim Aufbau des OTLP-Exports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportError {
    message: String,
}

impl ExportError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ExportError {}

/// Schweregrad eines exportierten LogRecords.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogSeverity {
    /// Normaler Ablauf.
    Info,
    /// Fachlich abgelehnt oder auffällig.
    Warn,
    /// Infrastruktur- oder Berechnungsfehler.
    Error,
}

impl LogSeverity {
    fn as_otel(self) -> Severity {
        match self {
            Self::Info => Severity::Info,
            Self::Warn => Severity::Warn,
            Self::Error => Severity::Error,
        }
    }
}

/// Laufzeit-Signale: Tracer, Meter, Logger und Instrument-Caches.
struct Signals {
    tracer: SdkTracer,
    meter: Meter,
    logger: SdkLogger,
    counters: Mutex<HashMap<&'static str, Counter<u64>>>,
    histograms: Mutex<HashMap<&'static str, Histogram<f64>>>,
    gauges: Mutex<HashMap<&'static str, Gauge<f64>>>,
}

static SIGNALS: OnceLock<Signals> = OnceLock::new();

/// Aktiver OTLP-Export eines Dienstes; beim Herunterfahren flushen.
pub struct OtlpExport {
    tracer_provider: SdkTracerProvider,
    meter_provider: SdkMeterProvider,
    logger_provider: SdkLoggerProvider,
}

impl OtlpExport {
    /// Flusht alle Signale und beendet die Provider.
    ///
    /// Ein Fehler wird je Signal auf `stderr` gemeldet, aber nicht
    /// weitergeworfen: Das Herunterfahren des Dienstes darf daran nicht
    /// scheitern.
    pub fn shutdown(&self) {
        report_shutdown(
            "Traces",
            self.tracer_provider.force_flush(),
            self.tracer_provider.shutdown(),
        );
        report_shutdown(
            "Metriken",
            self.meter_provider.force_flush(),
            self.meter_provider.shutdown(),
        );
        report_shutdown(
            "Logs",
            self.logger_provider.force_flush(),
            self.logger_provider.shutdown(),
        );
    }
}

fn report_shutdown(signal: &str, flushed: OTelSdkResult, stopped: OTelSdkResult) {
    if let Err(err) = flushed {
        eprintln!("OTLP-Export beim Herunterfahren nicht vollständig geflusht ({signal}): {err}");
    }
    if let Err(err) = stopped {
        eprintln!("OTLP-Export beim Herunterfahren nicht sauber beendet ({signal}): {err}");
    }
}

/// Baut die gRPC-Metadaten für einen Collector-Token.
fn bearer_metadata(token: Option<&str>) -> Option<MetadataMap> {
    let token = token?;
    let value = format!("Bearer {token}").parse().ok()?;
    let mut metadata = MetadataMap::new();
    metadata.insert("authorization", value);
    Some(metadata)
}

/// Ergänzt den Exporter-Builder um die Bearer-Metadaten, falls vorhanden.
fn with_bearer<B: WithTonicConfig>(builder: B, metadata: &Option<MetadataMap>) -> B {
    match metadata {
        Some(metadata) => builder.with_metadata(metadata.clone()),
        None => builder,
    }
}

/// Baut den OTLP-Export für Traces, Metriken und Logs auf.
///
/// Der Aufruf ist einmalig je Prozess; ein zweiter Aufruf wird als Fehler
/// gemeldet, statt den ersten Export still zu überschreiben.
pub fn init(config: ExportConfig) -> Result<OtlpExport, ExportError> {
    init_with_bearer(config, None)
}

/// Baut den OTLP-Export mit einem optionalen Collector-Token auf.
///
/// Der Token geht als `Authorization: Bearer …` an alle drei Exporter
/// (ADR-002 Entscheidung 5/6). Ohne Token bleibt der Export unverändert.
pub fn init_with_bearer(
    config: ExportConfig,
    bearer_token: Option<&str>,
) -> Result<OtlpExport, ExportError> {
    if SIGNALS.get().is_some() {
        return Err(ExportError::new("OTLP-Export ist bereits initialisiert."));
    }

    let resource = Resource::builder()
        .with_service_name(config.service_name.clone())
        .build();

    let metadata = bearer_metadata(bearer_token);
    let span_exporter = with_bearer(
        opentelemetry_otlp::SpanExporter::builder()
            .with_tonic()
            .with_endpoint(config.endpoint.clone()),
        &metadata,
    )
    .build()
    .map_err(|err| {
        ExportError::new(format!(
            "OTLP-Trace-Exporter konnte nicht erstellt werden: {err}"
        ))
    })?;
    let tracer_provider = SdkTracerProvider::builder()
        .with_batch_exporter(ReportingSpanExporter::new(span_exporter))
        .with_resource(resource.clone())
        .build();
    let tracer = tracer_provider.tracer("calculator-rust");
    global::set_tracer_provider(tracer_provider.clone());

    let metric_exporter = with_bearer(
        opentelemetry_otlp::MetricExporter::builder()
            .with_tonic()
            .with_endpoint(config.endpoint.clone())
            .with_temporality(Temporality::Cumulative),
        &metadata,
    )
    .build()
    .map_err(|err| {
        ExportError::new(format!(
            "OTLP-Metrik-Exporter konnte nicht erstellt werden: {err}"
        ))
    })?;
    let reader = PeriodicReader::builder(ReportingMetricExporter::new(metric_exporter))
        .with_interval(METRIC_EXPORT_INTERVAL)
        .build();
    let meter_provider = SdkMeterProvider::builder()
        .with_reader(reader)
        .with_resource(resource.clone())
        .build();
    let meter = meter_provider.meter("calculator-rust");
    global::set_meter_provider(meter_provider.clone());

    let log_exporter = with_bearer(
        opentelemetry_otlp::LogExporter::builder()
            .with_tonic()
            .with_endpoint(config.endpoint),
        &metadata,
    )
    .build()
    .map_err(|err| {
        ExportError::new(format!(
            "OTLP-Log-Exporter konnte nicht erstellt werden: {err}"
        ))
    })?;
    let logger_provider = SdkLoggerProvider::builder()
        .with_batch_exporter(ReportingLogExporter::new(log_exporter))
        .with_resource(resource)
        .build();
    let logger = logger_provider.logger("calculator-rust");

    let signals = Signals {
        tracer,
        meter,
        logger,
        counters: Mutex::new(HashMap::new()),
        histograms: Mutex::new(HashMap::new()),
        gauges: Mutex::new(HashMap::new()),
    };
    SIGNALS
        .set(signals)
        .map_err(|_| ExportError::new("OTLP-Export ist bereits initialisiert."))?;

    Ok(OtlpExport {
        tracer_provider,
        meter_provider,
        logger_provider,
    })
}

/// Baut den OTLP-Export mit einem Token-Provider statt eines statischen Werts.
///
/// Der Provider löst den Bearer zum Aufbauzeitpunkt auf; ein fehlender oder
/// abgelaufener Token führt zu einem Export ohne `Authorization`-Metadaten,
/// statt einen toten Token mitzuschicken.
pub fn init_with_token_provider<S: TokenSource>(
    config: ExportConfig,
    provider: &CachedTokenProvider<S>,
) -> Result<OtlpExport, ExportError> {
    let token = provider.bearer_at(SystemTime::now());
    init_with_bearer(config, token.as_deref())
}

/// Zählt einen Wert auf einem `u64`-Counter.
///
/// Ohne initialisierten Export ist der Aufruf ein No-op; die In-Process-
/// Aufzeichnung in den Diensten bleibt davon unabhängig.
pub fn record_counter(
    name: &'static str,
    unit: &'static str,
    description: &'static str,
    value: u64,
    attributes: &[(&'static str, &str)],
) {
    let Some(signals) = SIGNALS.get() else {
        return;
    };
    let attributes = key_values(attributes);
    let mut counters = signals
        .counters
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let counter = counters.entry(name).or_insert_with(|| {
        signals
            .meter
            .u64_counter(name)
            .with_unit(unit)
            .with_description(description)
            .build()
    });
    counter.add(value, &attributes);
}

/// Zeichnet einen Wert auf einem `f64`-Histogramm auf.
#[allow(clippy::too_many_arguments)]
pub fn record_histogram(
    name: &'static str,
    unit: &'static str,
    description: &'static str,
    boundaries: &[f64],
    value: f64,
    attributes: &[(&'static str, &str)],
) {
    let Some(signals) = SIGNALS.get() else {
        return;
    };
    let attributes = key_values(attributes);
    let mut histograms = signals
        .histograms
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let histogram = histograms.entry(name).or_insert_with(|| {
        let builder = signals
            .meter
            .f64_histogram(name)
            .with_unit(unit)
            .with_description(description);
        // Leere Grenzen bedeuten die OTLP-Standardgrenzen; ein explizit
        // leerer Bucket-Satz würde alle Werte in den +Inf-Bucket legen.
        let builder = if boundaries.is_empty() {
            builder
        } else {
            builder.with_boundaries(boundaries.to_vec())
        };
        builder.build()
    });
    histogram.record(value, &attributes);
}

/// Zeichnet einen Wert auf einem `f64`-Gauge auf.
///
/// Ein Gauge trägt den zuletzt aufgezeichneten Wert je Attributsatz; die
/// Perzentile der In-Process-Histogramme werden so als aktuelle Schätzung
/// exportiert. Ohne initialisierten Export ist der Aufruf ein No-op.
pub fn record_gauge(
    name: &'static str,
    unit: &'static str,
    description: &'static str,
    value: f64,
    attributes: &[(&'static str, &str)],
) {
    let Some(signals) = SIGNALS.get() else {
        return;
    };
    let attributes = key_values(attributes);
    let mut gauges = signals
        .gauges
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let gauge = gauges.entry(name).or_insert_with(|| {
        signals
            .meter
            .f64_gauge(name)
            .with_unit(unit)
            .with_description(description)
            .build()
    });
    gauge.record(value, &attributes);
}

/// Exportiert einen beendeten Span mit Dauer, Attributen, Span-Links und
/// optionalem Parent-Kontext.
///
/// Ist ein `parent` übergeben, trägt der Span dessen Trace-ID und wird als
/// Kind seines Span-ID geführt; ohne Parent beginnt eine neue Trace.
pub fn record_span(
    name: &'static str,
    attributes: &[(&'static str, &str)],
    links: &[crate::otel::SpanLink],
    duration_ms: f64,
    parent: Option<&crate::otel::TraceParent>,
) {
    let Some(signals) = SIGNALS.get() else {
        return;
    };
    let end = SystemTime::now();
    let start = end
        .checked_sub(Duration::from_secs_f64(duration_ms.max(0.0) / 1000.0))
        .unwrap_or(end);
    let links = links
        .iter()
        .filter_map(|link| {
            let trace_id = TraceId::from_hex(link.trace_id()).ok()?;
            let span_id = SpanId::from_hex(link.span_id()).ok()?;
            Some(Link::with_context(SpanContext::new(
                trace_id,
                span_id,
                TraceFlags::SAMPLED,
                true,
                TraceState::default(),
            )))
        })
        .collect();
    let context = match parent {
        Some(parent) => {
            let trace_id = TraceId::from_hex(parent.trace_id())
                .expect("geparster TraceParent hat eine gültige Trace-ID");
            let span_id = SpanId::from_hex(parent.span_id())
                .expect("geparster TraceParent hat eine gültige Span-ID");
            Context::new().with_remote_span_context(SpanContext::new(
                trace_id,
                span_id,
                TraceFlags::new(parent.trace_flags()),
                true,
                TraceState::default(),
            ))
        }
        None => Context::new(),
    };
    let mut span = SpanBuilder::from_name(name)
        .with_kind(SpanKind::Internal)
        .with_start_time(start)
        .with_attributes(key_values(attributes))
        .with_links(links)
        .start_with_context(&signals.tracer, &context);
    span.end_with_timestamp(end);
}

/// Exportiert einen LogRecord mit Severity, Body und Attributen.
pub fn emit_log(severity: LogSeverity, body: &str, attributes: &[(&'static str, &str)]) {
    let Some(signals) = SIGNALS.get() else {
        return;
    };
    let now = SystemTime::now();
    let mut record = signals.logger.create_log_record();
    record.set_timestamp(now);
    record.set_observed_timestamp(now);
    record.set_severity_number(severity.as_otel());
    record.set_severity_text(severity.as_otel().name());
    record.set_body(AnyValue::String(body.to_string().into()));
    for (key, value) in attributes {
        record.add_attribute(*key, value.to_string());
    }
    signals.logger.emit(record);
}

fn key_values(attributes: &[(&'static str, &str)]) -> Vec<KeyValue> {
    attributes
        .iter()
        .map(|(key, value)| KeyValue::new(*key, value.to_string()))
        .collect()
}

/// Meldender Span-Exporter: reicht den Fehler durch und protokolliert ihn.
#[derive(Debug)]
struct ReportingSpanExporter<E> {
    inner: E,
}

impl<E> ReportingSpanExporter<E> {
    fn new(inner: E) -> Self {
        Self { inner }
    }
}

impl<E: SpanExporter> SpanExporter for ReportingSpanExporter<E> {
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        let count = batch.len();
        let result = self.inner.export(batch).await;
        if let Err(err) = &result {
            eprintln!("OTLP-Trace-Export fehlgeschlagen ({count} Spans): {err}");
        }
        result
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.inner.shutdown_with_timeout(timeout)
    }

    fn force_flush(&self) -> OTelSdkResult {
        self.inner.force_flush()
    }

    fn set_resource(&mut self, resource: &Resource) {
        self.inner.set_resource(resource);
    }
}

/// Meldender Metrik-Exporter.
#[derive(Debug)]
struct ReportingMetricExporter<E> {
    inner: E,
}

impl<E> ReportingMetricExporter<E> {
    fn new(inner: E) -> Self {
        Self { inner }
    }
}

impl<E: PushMetricExporter> PushMetricExporter for ReportingMetricExporter<E> {
    async fn export(&self, metrics: &ResourceMetrics) -> OTelSdkResult {
        let result = self.inner.export(metrics).await;
        if let Err(err) = &result {
            eprintln!("OTLP-Metrik-Export fehlgeschlagen: {err}");
        }
        result
    }

    fn force_flush(&self) -> OTelSdkResult {
        self.inner.force_flush()
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.inner.shutdown_with_timeout(timeout)
    }

    fn temporality(&self) -> Temporality {
        self.inner.temporality()
    }
}

/// Meldender Log-Exporter.
#[derive(Debug)]
struct ReportingLogExporter<E> {
    inner: E,
}

impl<E> ReportingLogExporter<E> {
    fn new(inner: E) -> Self {
        Self { inner }
    }
}

impl<E: LogExporter> LogExporter for ReportingLogExporter<E> {
    async fn export(&self, batch: LogBatch<'_>) -> OTelSdkResult {
        let count = batch.iter().count();
        let result = self.inner.export(batch).await;
        if let Err(err) = &result {
            eprintln!("OTLP-Log-Export fehlgeschlagen ({count} Records): {err}");
        }
        result
    }

    fn event_enabled(&self, level: Severity, target: &str, name: Option<&str>) -> bool {
        self.inner.event_enabled(level, target, name)
    }

    fn set_resource(&mut self, resource: &Resource) {
        self.inner.set_resource(resource);
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.inner.shutdown_with_timeout(timeout)
    }
}
