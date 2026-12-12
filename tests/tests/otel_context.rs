//! TASK-5 (M4 calc-core): OTel-Helfer in `calc_core`.
//!
//! Roter Test gegen den Vertrag aus docs/SPECS.md §11 ("crates/calc-core ...
//! OTel-Helfer"), docs/testing.md (Unit-Tests: "OTel-Kontext, Traceparent und
//! Span-Link-Helfer") und docs/PROJECT.md (calc-core: "... OTel-Helfer").
//! Der Span-Link entsteht aus dem in Redis gespeicherten Backend-
//! `traceparent` und verknüpft den Consume-Span (docs/SPECS.md §5/§7).
//!
//! Das `traceparent`-Format ist W3C Trace Context:
//! `version-trace_id-span_id-flags` mit 2/32/16/2 Hex-Zeichen in
//! Kleinschreibung; `trace_id` und `span_id` dürfen nicht aus lauter Nullen
//! bestehen, Version `ff` ist ungültig. Bei `version > 00` werden die ersten
//! vier Felder geparst und weitere Felder künftiger Versionen ignoriert
//! (W3C-Vorwärtskompatibilität); bei `version == 00` sind Zusatzfelder ein
//! Fehler.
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

/// W3C verlangt Hex-Ziffern in Kleinschreibung. Großbuchstaben in `version`,
/// `trace_id`, `span_id` oder `flags` werden abgelehnt.
#[test]
fn uppercase_hex_is_rejected() {
    let cases: [(&str, &str); 4] = [
        (
            "version",
            "0A-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
        ),
        (
            "trace_id",
            "00-4BF92F3577B34DA6A3CE929D0E0E4736-00f067aa0ba902b7-01",
        ),
        (
            "span_id",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00F067AA0BA902B7-01",
        ),
        (
            "flags",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-0A",
        ),
    ];
    for (label, input) in cases {
        assert!(
            TraceParent::parse(input).is_none(),
            "TraceParent::parse hätte Großschreibung in {label} ablehnen müssen"
        );
    }
}

/// Nicht-Hex-Zeichen werden in jedem Feld abgelehnt, nicht nur in `trace_id`
/// (das bereits `invalid_traceparents_are_rejected` abdeckt).
#[test]
fn non_hex_characters_are_rejected_per_field() {
    let cases: [(&str, &str); 3] = [
        (
            "version",
            "0g-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
        ),
        (
            "span_id",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902bg-01",
        ),
        (
            "flags",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-0g",
        ),
    ];
    for (label, input) in cases {
        assert!(
            TraceParent::parse(input).is_none(),
            "TraceParent::parse hätte Nicht-Hex in {label} ablehnen müssen"
        );
    }
}

/// Unicode/Multibyte-Zeichen sind kein Hex. Sie werden abgelehnt, egal ob die
/// UTF-8-Byte-Länge zufällig zur Feldlänge passt (`é` ist zwei Bytes) oder
/// nicht (Vollbreite-Ziffern sind drei Bytes je Zeichen).
#[test]
fn unicode_and_multibyte_input_is_rejected() {
    let cases: [(&str, String); 5] = [
        ("version", format!("é-{TRACE_ID}-{SPAN_ID}-01")),
        (
            "trace_id",
            format!("00-{}-{SPAN_ID}-01", "é".repeat(16)),
        ),
        (
            "span_id",
            format!("00-{TRACE_ID}-{}-01", "é".repeat(8)),
        ),
        ("flags", format!("00-{TRACE_ID}-{SPAN_ID}-é")),
        (
            "version (Vollbreite)",
            format!("００-{TRACE_ID}-{SPAN_ID}-01"),
        ),
    ];
    for (label, input) in cases {
        assert!(
            TraceParent::parse(&input).is_none(),
            "TraceParent::parse hätte Unicode in {label} ablehnen müssen"
        );
    }
}

/// W3C-Vorwärtskompatibilität: Bei `version > 00` werden die ersten vier
/// Felder geparst; zusätzliche Felder künftiger Versionen werden ignoriert.
#[test]
fn future_version_parses_first_four_fields_and_ignores_trailing_fields() {
    let input = format!("01-{TRACE_ID}-{SPAN_ID}-01-zusatzfeld");
    let trace_parent = parse(&input);
    assert_eq!(trace_parent.version(), "01");
    assert_eq!(trace_parent.trace_id(), TRACE_ID);
    assert_eq!(trace_parent.span_id(), SPAN_ID);
    assert_eq!(trace_parent.trace_flags(), 0x01);
}

/// Regression: Bei `version == 00` bleiben Zusatzfelder ein Fehler. Nur
/// künftige Versionen erhalten die Vorwärtskompatibilität.
#[test]
fn version_00_with_trailing_fields_is_rejected() {
    let input = format!("00-{TRACE_ID}-{SPAN_ID}-01-zusatzfeld");
    assert!(
        TraceParent::parse(&input).is_none(),
        "TraceParent::parse hätte Zusatzfelder bei Version 00 ablehnen müssen"
    );
}

/// Version `ff` ist ausdrücklich ungültig, auch wenn die ersten vier Felder
/// gültig wären und Zusatzfelder vorhanden sind.
#[test]
fn version_ff_is_rejected_even_with_trailing_fields() {
    let input = format!("ff-{TRACE_ID}-{SPAN_ID}-01-zusatzfeld");
    assert!(
        TraceParent::parse(&input).is_none(),
        "TraceParent::parse hätte Version ff ablehnen müssen"
    );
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
