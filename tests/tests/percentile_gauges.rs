//! Perzentil-Gauges der Dauer-Histogramme.
//!
//! Die Gauges `*.p50`/`*.p95`/`*.p99` werden nicht gemessen, sondern aus den
//! Bucket-Zählungen der Histogramme geschätzt
//! (`crates/calc-core/src/percentile.rs`) und je Operator in
//! `services/{backend,frontend}/src/telemetry.rs` über `otlp::record_gauge`
//! exportiert. Der Gauge-Wert ist genau das Ergebnis von
//! `HistogramSnapshot::percentile(BOUNDARIES, quantile)`; ohne beobachtete
//! Werte liefert das `None` und der Exporter lässt den Datenpunkt aus
//! (`docs/observability.md`, Abschnitt „Metriken").
//!
//! Die exportierten Gauge-Datenpunkte selbst sind nur am OTLP/gRPC-Exporter
//! beobachtbar; der Test prüft deshalb die Werte an der Bindung, an der sie
//! entstehen: bekannte Verteilung → bekannter p50/p95/p99, leere Verteilung →
//! kein Datenpunkt, ein einzelner Wert → exakt dieser Wert.

use std::time::Duration;

use calc_backend::telemetry::{
    ComputeSpan, HistogramSnapshot, COMPUTE_DURATION_BUCKETS_MS, COMPUTE_DURATION_METRIC,
    COMPUTE_DURATION_PERCENTILES,
};
use calc_frontend::telemetry::{
    record_mq_wait, HistogramSnapshot as FrontendHistogramSnapshot, MQ_WAIT_DURATION_BUCKETS_MS,
    MQ_WAIT_DURATION_METRIC, MQ_WAIT_DURATION_PERCENTILES,
};

/// Toleranz der linearen Interpolation: die Bucket-Fraktionen sind nicht exakt
/// binär darstellbar.
const EPSILON: f64 = 1e-9;

fn assert_close(actual: f64, expected: f64, context: &str) {
    assert!(
        (actual - expected).abs() <= EPSILON,
        "{context}: erwartet {expected}, war {actual}"
    );
}

/// Prüft, dass eine Perzentil-Liste genau p50/p95/p99 mit den dokumentierten
/// Namen für das Basis-Histogramm enthält.
fn assert_gauges(list: &[(f64, &str)], base: &str) {
    let expected = [
        (0.50, format!("{base}.p50")),
        (0.95, format!("{base}.p95")),
        (0.99, format!("{base}.p99")),
    ];
    assert_eq!(
        list.len(),
        expected.len(),
        "{base}: genau drei Perzentil-Gauges erwartet"
    );
    for ((quantile, name), (expected_quantile, expected_name)) in list.iter().zip(expected.iter()) {
        assert_eq!(quantile, expected_quantile, "{base}: falsches Quantil");
        assert_eq!(name, expected_name, "{base}: falscher Gauge-Name");
    }
}

/// Die Gauge-Namen und Quantile entsprechen dem Vertrag in
/// `docs/observability.md` für `compute.duration` und `mq_wait.duration`.
#[test]
fn percentile_gauges_match_the_documented_contract() {
    assert_gauges(COMPUTE_DURATION_PERCENTILES, COMPUTE_DURATION_METRIC);
    assert_gauges(MQ_WAIT_DURATION_PERCENTILES, MQ_WAIT_DURATION_METRIC);
}

/// Bekannte Verteilung an der Frontend-Bindung: 50 Werte bis 1 ms und 50 Werte
/// bis 10 ms ergeben p50 = 1, p95 = 9.5, p99 = 9.9.
#[test]
fn known_mq_wait_distribution_yields_known_percentiles() {
    let operator = "prover-percentile-mq-wait-known";
    for _ in 0..50 {
        record_mq_wait(operator, 1.0);
    }
    for _ in 0..50 {
        record_mq_wait(operator, 10.0);
    }

    let snapshot = calc_frontend::telemetry::snapshot();
    let histogram = snapshot
        .mq_wait_duration_ms
        .get(operator)
        .expect("Histogramm calculator.frontend.mq_wait.duration fehlt");
    assert_eq!(histogram.count, 100);
    assert_eq!(histogram.min_ms, 1.0);
    assert_eq!(histogram.max_ms, 10.0);

    let values: Vec<f64> = MQ_WAIT_DURATION_PERCENTILES
        .iter()
        .map(|&(quantile, name)| {
            histogram
                .percentile(MQ_WAIT_DURATION_BUCKETS_MS, quantile)
                .unwrap_or_else(|| panic!("Gauge {name} hat keinen Wert"))
        })
        .collect();
    assert_close(values[0], 1.0, "mq_wait p50");
    assert_close(values[1], 9.5, "mq_wait p95");
    assert_close(values[2], 9.9, "mq_wait p99");
}

/// Der offene `+Inf`-Bucket wird durch den größten beobachteten Wert begrenzt:
/// 50 Werte bis 1 ms und 50 Werte bei 20000 ms ergeben p95 = 19000 ms.
#[test]
fn open_bucket_percentiles_are_bounded_by_the_largest_value() {
    let operator = "prover-percentile-mq-wait-open";
    for _ in 0..50 {
        record_mq_wait(operator, 1.0);
    }
    for _ in 0..50 {
        record_mq_wait(operator, 20_000.0);
    }

    let snapshot = calc_frontend::telemetry::snapshot();
    let histogram = snapshot
        .mq_wait_duration_ms
        .get(operator)
        .expect("Histogramm calculator.frontend.mq_wait.duration fehlt");

    let p50 = histogram
        .percentile(MQ_WAIT_DURATION_BUCKETS_MS, 0.50)
        .expect("p50");
    let p95 = histogram
        .percentile(MQ_WAIT_DURATION_BUCKETS_MS, 0.95)
        .expect("p95");
    let p99 = histogram
        .percentile(MQ_WAIT_DURATION_BUCKETS_MS, 0.99)
        .expect("p99");
    assert_close(p50, 1.0, "mq_wait p50");
    assert_close(p95, 19_000.0, "mq_wait p95");
    assert_close(p99, 19_800.0, "mq_wait p99");
}

/// Bekannte Verteilung für das Backend: Die Dauern entstehen aus real
/// gemessenen Zeiten, deshalb wird die Bucket-Verteilung an der öffentlichen
/// Snapshot-Grenze mit den echten `COMPUTE_DURATION_BUCKETS_MS` gebaut.
#[test]
fn known_compute_duration_distribution_yields_known_percentiles() {
    let mut buckets = vec![0u64; COMPUTE_DURATION_BUCKETS_MS.len() + 1];
    buckets[0] = 50; // 50 Werte bis 1 ms
    buckets[3] = 50; // 50 Werte bis 10 ms
    let histogram = HistogramSnapshot {
        count: 100,
        sum_ms: 550.0,
        min_ms: 1.0,
        max_ms: 10.0,
        buckets,
    };

    let expected = [(0.50, 1.0), (0.95, 9.5), (0.99, 9.9)];
    for (&(quantile, name), &(_, target)) in COMPUTE_DURATION_PERCENTILES.iter().zip(expected.iter())
    {
        let value = histogram
            .percentile(COMPUTE_DURATION_BUCKETS_MS, quantile)
            .unwrap_or_else(|| panic!("Gauge {name} hat keinen Wert"));
        assert_close(value, target, name);
    }
}

/// Live-Bindung des Backends: aufgezeichnete Spans liefern Gauges, die im
/// beobachteten Bereich [min, max] liegen und aufsteigend geordnet sind.
#[test]
fn recorded_compute_durations_export_percentiles_within_the_observed_range() {
    let operator = "prover-percentile-compute-live";
    for millis in [1u64, 5, 20] {
        let span = ComputeSpan::start("prover-percentile-span", operator);
        std::thread::sleep(Duration::from_millis(millis));
        drop(span);
    }

    let snapshot = calc_backend::telemetry::snapshot();
    let histogram = snapshot
        .compute_duration_ms
        .get(operator)
        .expect("Histogramm calculator.backend.compute.duration fehlt");
    assert_eq!(histogram.count, 3);
    assert!(
        histogram.max_ms >= 20.0,
        "längste Dauer muss mindestens 20 ms sein, war {}",
        histogram.max_ms
    );

    let values: Vec<f64> = COMPUTE_DURATION_PERCENTILES
        .iter()
        .map(|&(quantile, name)| {
            histogram
                .percentile(COMPUTE_DURATION_BUCKETS_MS, quantile)
                .unwrap_or_else(|| panic!("Gauge {name} hat keinen Wert"))
        })
        .collect();
    for value in &values {
        assert!(
            (histogram.min_ms..=histogram.max_ms).contains(value),
            "Perzentil {value} liegt außerhalb von [{}, {}]",
            histogram.min_ms,
            histogram.max_ms
        );
    }
    assert!(
        values[0] <= values[1] && values[1] <= values[2],
        "Perzentile sind nicht aufsteigend: {values:?}"
    );
}

/// Ein einzelner beobachteter Wert wird für jedes Quantil exakt exportiert.
#[test]
fn single_observation_exports_itself_for_every_percentile() {
    let operator = "prover-percentile-mq-wait-single";
    record_mq_wait(operator, 7.0);

    let snapshot = calc_frontend::telemetry::snapshot();
    let histogram = snapshot
        .mq_wait_duration_ms
        .get(operator)
        .expect("Histogramm calculator.frontend.mq_wait.duration fehlt");
    for &(quantile, name) in MQ_WAIT_DURATION_PERCENTILES {
        assert_eq!(
            histogram.percentile(MQ_WAIT_DURATION_BUCKETS_MS, quantile),
            Some(7.0),
            "Gauge {name} muss den einzigen Wert exakt tragen"
        );
    }
}

/// Leere Verteilung: kein Perzentil und damit kein Gauge-Datenpunkt, für beide
/// Dauer-Histogramme.
#[test]
fn empty_distribution_has_no_percentile_gauge() {
    let empty_backend = HistogramSnapshot {
        count: 0,
        sum_ms: 0.0,
        min_ms: 0.0,
        max_ms: 0.0,
        buckets: vec![0; COMPUTE_DURATION_BUCKETS_MS.len() + 1],
    };
    for &(quantile, name) in COMPUTE_DURATION_PERCENTILES {
        assert_eq!(
            empty_backend.percentile(COMPUTE_DURATION_BUCKETS_MS, quantile),
            None,
            "Gauge {name} darf bei leerer Verteilung keinen Datenpunkt haben"
        );
    }

    let empty_frontend = FrontendHistogramSnapshot {
        count: 0,
        sum_ms: 0.0,
        min_ms: 0.0,
        max_ms: 0.0,
        buckets: vec![0; MQ_WAIT_DURATION_BUCKETS_MS.len() + 1],
    };
    for &(quantile, name) in MQ_WAIT_DURATION_PERCENTILES {
        assert_eq!(
            empty_frontend.percentile(MQ_WAIT_DURATION_BUCKETS_MS, quantile),
            None,
            "Gauge {name} darf bei leerer Verteilung keinen Datenpunkt haben"
        );
    }

    // Auch ohne materialisierte Buckets (Count 0) gibt es keinen Wert.
    let bare = HistogramSnapshot {
        count: 0,
        sum_ms: 0.0,
        min_ms: 0.0,
        max_ms: 0.0,
        buckets: Vec::new(),
    };
    for &(quantile, name) in COMPUTE_DURATION_PERCENTILES {
        assert_eq!(
            bare.percentile(COMPUTE_DURATION_BUCKETS_MS, quantile),
            None,
            "Gauge {name} darf ohne Buckets keinen Datenpunkt haben"
        );
    }
}
