//! F-01/F-33: OTLP-Export der Rust-Telemetrie (`calc_core::otlp`).
//!
//! Der Export baut je Dienst Exporter für Traces, Metriken und Logs auf
//! (`crates/calc-core/src/otlp.rs`). Geprüft wird das Verhalten an der
//! Modulgrenze:
//!
//! - ein zweiter `init` ist harmlos: er liefert einen gemeldeten Fehler,
//!   statt den ersten Export still zu überschreiben,
//! - `shutdown` flusht: die vorher aufgezeichneten Signale werden exportiert,
//! - ein nicht erreichbarer Collector stürzt den Prozess nicht ab; jeder
//!   fehlgeschlagene Export wird mit Signal und Anzahl auf `stderr`
//!   ausgewiesen (kein stiller Fallback).
//!
//! `otlp::init` setzt prozessglobale Provider und merkt sich den Zustand in
//! einem `OnceLock`; ein zweiter Lauf im selben Prozess wäre nicht möglich.
//! Deshalb läuft der eigentliche Nachweis in einem Kindprozess: dieses
//! Testbinary wird mit `--exact <helfer> --ignored` erneut aufgerufen und
//! `stderr` wird eingefangen.

use std::process::Command;

use calc_core::otlp::{self, ExportConfig, LogSeverity};

/// Name des ignorierten Helfer-Tests im selben Binary.
const HELPER: &str = "otlp_export_child_proves_lifecycle";
/// Markiert den Kindprozess; ohne sie verweigert der Helfer die Arbeit.
const CHILD_ENV: &str = "OTLP_EXPORT_CHILD";

fn unreachable_config() -> ExportConfig {
    ExportConfig {
        service_name: "otlp-export-test".to_string(),
        // Port 1 lehnt die Verbindung sofort ab: kein Hänger im Test.
        endpoint: "http://localhost:1".to_string(),
    }
}

#[test]
fn otlp_export_survives_unreachable_collector() {
    let exe = std::env::current_exe().expect("Pfad des Testbinary");
    let output = Command::new(exe)
        .args([HELPER, "--exact", "--ignored", "--nocapture"])
        .env(CHILD_ENV, "1")
        .output()
        .expect("Kindprozess startet");
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Ein Absturz oder eine fehlgeschlagene Helfer-Zusicherung endet nicht mit 0.
    assert!(
        output.status.success(),
        "Kindprozess scheiterte ({:?}):\n{stderr}",
        output.status
    );
    // Jedes Signal wird sichtbar gemeldet, nicht verschluckt. Die Meldungen
    // entstehen erst beim Flush in `shutdown`; ihr Fehlen hieße: kein Flush.
    for expected in [
        "OTLP-Trace-Export fehlgeschlagen",
        "OTLP-Metrik-Export fehlgeschlagen",
        "OTLP-Log-Export fehlgeschlagen",
    ] {
        assert!(
            stderr.contains(expected),
            "sichtbare Meldung fehlt: {expected:?}\nstderr:\n{stderr}"
        );
    }
}

/// Führt den Export-Lebenslauf im Kindprozess aus.
///
/// Absichtlich ignoriert: im normalen Lauf gibt es keinen Kindprozess und
/// damit keinen frischen Prozesszustand. Der Eltern-Test startet ihn gezielt.
/// Der OTLP/gRPC-Exporter braucht eine Tokio-Reactor-Umgebung; mehrere Worker
/// verhindern, dass das blockierende Flush die Export-Tasks aushungert.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "läuft nur als Kindprozess von otlp_export_survives_unreachable_collector"]
async fn otlp_export_child_proves_lifecycle() {
    assert_eq!(
        std::env::var(CHILD_ENV).as_deref(),
        Ok("1"),
        "Helfer läuft nur als Kindprozess"
    );

    let export = match otlp::init(unreachable_config()) {
        Ok(export) => export,
        Err(err) => panic!("erster OTLP-init muss gelingen: {err}"),
    };

    // Doppel-init: gemeldeter Fehler statt stillem Überschreiben.
    match otlp::init(unreachable_config()) {
        Ok(_) => panic!("zweiter OTLP-init darf nicht gelingen"),
        Err(err) => assert_eq!(err.to_string(), "OTLP-Export ist bereits initialisiert."),
    }

    // Je Signal einen Datensatz aufzeichnen; `shutdown` muss ihn flushen.
    otlp::record_counter(
        "test.counter",
        "1",
        "Testzähler",
        1,
        &[("signal", "counter")],
    );
    otlp::record_histogram(
        "test.histogram",
        "ms",
        "Testhistogramm",
        &[1.0, 2.0],
        1.5,
        &[("signal", "histogram")],
    );
    otlp::record_span("test.span", &[("signal", "span")], &[], 1.0, None);
    otlp::emit_log(LogSeverity::Info, "Testlog", &[("signal", "log")]);

    export.shutdown();
}
