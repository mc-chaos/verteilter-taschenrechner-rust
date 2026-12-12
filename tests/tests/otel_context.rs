//! TASK-5 (M4 calc-core): OTel-Helfer in `calc_core`.
//!
//! Roter Test gegen den Vertrag aus docs/SPECS.md §11 ("crates/calc-core ...
//! OTel-Helfer"), docs/testing.md (Unit-Tests: "OTel-Kontext, Traceparent und
//! Span-Link-Helfer") und docs/PROJECT.md (calc-core: "... OTel-Helfer").
//! Der Span-Link entsteht aus dem in Redis gespeicherten Backend-
//! `traceparent` und verknüpft den Consume-Span (docs/SPECS.md §5/§7).
//!
//! Das `traceparent`-Format ist W3C Trace Context:
//! `version-trace_id-span_id-flags` mit 2/32/16/2 Hex-Zeichen; `trace_id` und
//! `span_id` dürfen nicht aus lauter Nullen bestehen, Version `ff` ist
//! ungültig.
//!
//! Bewusst kein `unwrap`/`assert_eq` auf `TraceParent`/`SpanLink`: Der
//! Vertrag garantiert weder `Debug` noch `PartialEq`; verglichen werden die
//! Hex-Strings über die Accessoren.

use calc_core::otel::{SpanLink, TraceParent};

const TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
const TRACE_ID: &str = "4bf92f3577b34da6a3ce929d0e0e4736";
const SPAN_ID: &str = "00f067aa0ba902b7";

/// Parst ein für den Test gültiges `traceparent`. Ein Fehler bricht den Test
/// mit Eingabe ab (kein stilles Fallback).
fn parse(input: &str) -> TraceParent {
    match TraceParent::parse(input) {
        Some(trace_parent) => trace_parent,
        None => panic!("TraceParent::parse({input:?}) hätte gültig sein müssen"),
    }
}

/// Ein gültiges W3C-`traceparent` liefert Trace-ID, Span-ID und Flags.
#[test]
fn valid_traceparent_exposes_trace_id_span_id_and_flags() {
    let trace_parent = parse(TRACEPARENT);
    assert_eq!(trace_parent.trace_id(), TRACE_ID);
    assert_eq!(trace_parent.span_id(), SPAN_ID);
    assert_eq!(trace_parent.trace_flags(), 0x01);
}

/// `Display` gibt das kanonische `traceparent` unverändert zurück: gleiche
/// Feldreihenfolge, Kleinschreibung, keine Normalisierung der IDs.
#[test]
fn traceparent_display_round_trips_canonical_form() {
    assert_eq!(parse(TRACEPARENT).to_string(), TRACEPARENT);
}

/// Ungültige `traceparent`-Werte werden abgelehnt, nicht stillschweigend
/// akzeptiert: leere Eingabe, falsche Feldzahl, falsche Längen, Nicht-Hex,
/// Version `ff` sowie `trace_id` oder `span_id` aus lauter Nullen.
#[test]
fn invalid_traceparents_are_rejected() {
    let cases: [(&str, &str); 9] = [
        ("leere Eingabe", ""),
        (
            "zu wenige Felder",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7",
        ),
        (
            "trace_id zu kurz",
            "00-4bf92f3577b34da6a3ce929d0e0e473-00f067aa0ba902b7-01",
        ),
        (
            "span_id zu kurz",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b-01",
        ),
        (
            "flags zu kurz",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-1",
        ),
        (
            "Nicht-Hex in trace_id",
            "00-4bf92f3577b34da6a3ce929d0e0e473g-00f067aa0ba902b7-01",
        ),
        (
            "Version ff",
            "ff-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
        ),
        (
            "trace_id aus lauter Nullen",
            "00-00000000000000000000000000000000-00f067aa0ba902b7-01",
        ),
        (
            "span_id aus lauter Nullen",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-0000000000000000-01",
        ),
    ];
    for (label, input) in cases {
        assert!(
            TraceParent::parse(input).is_none(),
            "TraceParent::parse hätte {label} ablehnen müssen"
        );
    }
}

/// Der Span-Link aus dem gespeicherten Backend-`traceparent` trägt genau
/// dessen Trace-ID und Span-ID (nicht die Flags) und verknüpft damit den
/// Consume-Span (docs/SPECS.md §5/§7).
#[test]
fn span_link_carries_trace_and_span_id_of_the_stored_traceparent() {
    let trace_parent = parse(TRACEPARENT);
    let link = SpanLink::from_traceparent(&trace_parent);
    assert_eq!(link.trace_id(), TRACE_ID);
    assert_eq!(link.span_id(), SPAN_ID);
}
