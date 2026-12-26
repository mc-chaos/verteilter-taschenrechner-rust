//! TASK-73: Stream-Fehlercodes unterscheiden (Rechen- vs. Publikationsfehler).
//!
//! Befund F9 aus TASK-51.1.2: Das Frontend unterscheidet Rechen- und
//! Publikationsfehler nicht, weil `error_code` beim Parsen des Stream-Eintrags
//! verworfen wird. Dieser Test fixiert den geforderten oeffentlichen Vertrag:
//!
//! Backend (`calc_backend::ports`):
//! - `StreamErrorKind` mit den Varianten `Calculation` und `Publication`.
//! - `error_stream_fields_for(kind, calculation_id, traceparent)` liefert die
//!   vier Felder in unveraenderter SPECS-§5-Reihenfolge
//!   (`status`, `error_code`, `detail`, `traceparent`). `Calculation` behaelt
//!   `error_code=INTERNAL_ERROR` (bestehender Vertrag), `Publication` traegt
//!   `error_code=PUBLISH_ERROR`.
//! - `error_stream_fields(id, tp)` bleibt der Rechenfehler-Fall.
//!
//! Frontend (`calc_frontend`):
//! - `redis_reader::outcome_from_fields` ist oeffentlich und wertet
//!   `error_code` aus: `INTERNAL_ERROR` ergibt `StreamOutcome::ErrorEvent`,
//!   `PUBLISH_ERROR` ergibt `StreamOutcome::PublicationErrorEvent`.

use std::collections::HashMap;

use calc_backend::ports::{
    error_stream_fields, error_stream_fields_for, StreamErrorKind,
};
use calc_frontend::ports::StreamOutcome;
use calc_frontend::redis_reader::outcome_from_fields;

const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";
const TRACEPARENT: &str = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";

/// Exakte Feldreihenfolge des Fehlerereignisses (SPECS §5).
const EXPECTED_ORDER: [&str; 4] = ["status", "error_code", "detail", "traceparent"];

fn keys(fields: &[(String, String)]) -> Vec<&str> {
    fields.iter().map(|(key, _)| key.as_str()).collect()
}

fn value<'a>(fields: &'a [(String, String)], key: &str) -> Option<&'a str> {
    fields
        .iter()
        .find(|(field, _)| field == key)
        .map(|(_, val)| val.as_str())
}

/// Rechen- und Publikationsfehler muessen sich im Stream-Eintrag am
/// `error_code` unterscheiden lassen, ohne die SPECS-§5-Feldreihenfolge zu
/// aendern. Ein gemeinsamer generischer Code genuegt nicht.
#[test]
fn error_stream_fields_distinguish_calculation_and_publication() {
    let calculation =
        error_stream_fields_for(StreamErrorKind::Calculation, UUID, Some(TRACEPARENT));
    let publication =
        error_stream_fields_for(StreamErrorKind::Publication, UUID, Some(TRACEPARENT));

    assert_eq!(
        keys(&calculation),
        EXPECTED_ORDER.to_vec(),
        "Rechenfehler muss die SPECS-§5-Reihenfolge einhalten"
    );
    assert_eq!(
        keys(&publication),
        EXPECTED_ORDER.to_vec(),
        "Publikationsfehler muss die SPECS-§5-Reihenfolge einhalten"
    );

    assert_eq!(value(&calculation, "status"), Some("error"));
    assert_eq!(value(&publication, "status"), Some("error"));

    let calculation_code = value(&calculation, "error_code")
        .expect("Rechenfehler muss ein error_code-Feld tragen");
    let publication_code = value(&publication, "error_code")
        .expect("Publikationsfehler muss ein error_code-Feld tragen");

    assert_eq!(
        calculation_code, "INTERNAL_ERROR",
        "der bestehende Rechenfehler-Code bleibt INTERNAL_ERROR"
    );
    assert_eq!(
        publication_code, "PUBLISH_ERROR",
        "ein Publikationsfehler braucht einen eigenen Code"
    );
    assert_ne!(
        calculation_code, publication_code,
        "Rechen- und Publikationsfehler duerfen nicht denselben Code tragen"
    );

    assert_eq!(
        value(&calculation, "detail"),
        Some("Berechnung fehlgeschlagen"),
        "das Detail des Rechenfehlers bleibt die feste SPECS-Zeile"
    );
    assert!(
        value(&publication, "detail").is_some_and(|detail| !detail.is_empty()),
        "auch der Publikationsfehler braucht eine nicht-leere Detailzeile"
    );

    assert_eq!(value(&calculation, "traceparent"), Some(TRACEPARENT));
    assert_eq!(value(&publication, "traceparent"), Some(TRACEPARENT));

    assert_eq!(
        error_stream_fields(UUID, Some(TRACEPARENT)),
        calculation,
        "error_stream_fields bleibt der Rechenfehler-Fall"
    );
}

/// Felder eines Fehlerereignisses, wie das Backend sie in den Stream schreibt.
fn error_fields(error_code: &str) -> HashMap<String, String> {
    HashMap::from([
        ("status".to_string(), "error".to_string()),
        ("error_code".to_string(), error_code.to_string()),
        (
            "detail".to_string(),
            "Berechnung fehlgeschlagen".to_string(),
        ),
        ("traceparent".to_string(), TRACEPARENT.to_string()),
    ])
}

/// Das Frontend muss `error_code` auswerten, statt jeden Fehler als
/// denselben `ErrorEvent` zu behandeln. Sonst bleibt ein Publikationsfehler
/// von einem Rechenfehler ununterscheidbar (Befund F9).
#[test]
fn frontend_maps_error_code_to_distinct_outcomes() {
    let calculation = outcome_from_fields(&error_fields("INTERNAL_ERROR"), UUID);
    assert!(
        matches!(calculation, StreamOutcome::ErrorEvent),
        "INTERNAL_ERROR muss weiterhin der Rechenfehler-ErrorEvent sein"
    );

    let publication = outcome_from_fields(&error_fields("PUBLISH_ERROR"), UUID);
    assert!(
        matches!(publication, StreamOutcome::PublicationErrorEvent),
        "PUBLISH_ERROR muss als eigener Publikationsfehler ankommen"
    );
}
