//! TASK-14: Operandenvalidierung in `calc_core`.
//!
//! Roter Test gegen den API-Vertrag aus dem Task: `Operand` als Enum
//! (`Text(&str)`, `Bool(bool)`, `Unsupported`), `Decimal::parse_operand`
//! und `Operator::parse` für `+`, `-`, `*`, `/`. Die Fehlertexte stammen
//! wörtlich aus docs/SPECS.md Abschnitt 2 (Tabelle der verifizierten
//! Fehlermeldungen); Grenzwerte sind inklusiv: genau zehn
//! Nachkommastellen und Betrag genau 1e12 sind gültig.
//!
//! Bewusst keine `unwrap`/`unwrap_err`/`expect_err` auf
//! `Result<_, CalcError>`: Der Vertrag garantiert `Display`, nicht
//! `Debug`. Auch `Operand` und `Operator` werden ohne `Debug`/`PartialEq`
//! geprüft (Match bzw. `matches!` statt `assert_eq` auf den Typen).
//!
//! Ergänzung aus dem Devil-Gate: skalenabhängige Bereichsgrenze
//! ("1000000000000.0000000000" ist Ok, "1000000000000.0000000001" ist
//! Err), wissenschaftliche Notation ("1e12") ist kein akzeptiertes
//! Eingabeformat, und Division durch negative Null bleibt abgelehnt
//! (bestehender `div`-Vertrag).

use calc_core::{Decimal, Operand, Operator};

/// Ein Operand muss mit exakt der erwarteten Meldung abgelehnt werden.
/// Ein Ok ist ein Fehler; die Meldung wird über `Display` verglichen,
/// nie verschluckt.
fn assert_rejected(label: &str, operand: Operand<'_>, expected_message: &str) {
    match Decimal::parse_operand(operand) {
        Err(err) => assert_eq!(
            err.to_string(),
            expected_message,
            "Fehlermeldung für {label}"
        ),
        Ok(value) => panic!(
            "{label} hätte abgelehnt werden müssen, ergab aber {}",
            value.to_canonical_string()
        ),
    }
}

/// Ein gültiger Operand muss parsebar sein. Ein Parse-Fehler bricht den
/// Test mit Eingabe und Meldung ab (kein stilles Fallback).
fn parse_ok(label: &str, operand: Operand<'_>) -> Decimal {
    match Decimal::parse_operand(operand) {
        Ok(value) => value,
        Err(err) => panic!("{label} hätte gültig sein müssen: {err}"),
    }
}

/// Boolesche Operanden sind in beiden Ausprägungen abgelehnt, mit
/// wörtlicher Meldung.
#[test]
fn bool_operands_are_rejected_with_exact_message() {
    const MESSAGE: &str = "Boolesche Werte sind als Operanden nicht erlaubt.";
    assert_rejected("Operand::Bool(true)", Operand::Bool(true), MESSAGE);
    assert_rejected("Operand::Bool(false)", Operand::Bool(false), MESSAGE);
}

/// Inkompatible Eingabetypen (`Unsupported`) sind mit wörtlicher Meldung
/// abgelehnt.
#[test]
fn unsupported_operand_is_rejected_with_exact_message() {
    assert_rejected(
        "Operand::Unsupported",
        Operand::Unsupported,
        "Der Operand muss eine Zahl oder ein numerischer String sein.",
    );
}

/// Strukturell ungültige Strings sind mit wörtlicher Meldung abgelehnt.
/// "1,5" gehört dazu: Komma-Normalisierung ist Sache der WebUI, nicht
/// des Kerns (docs/SPECS.md Abschnitt 2).
#[test]
fn structurally_invalid_text_is_rejected_with_exact_message() {
    const MESSAGE: &str = "Der Operand ist keine gültige Dezimalzahl.";
    for input in ["abc", "", "1.2.3", "1,5", "--1", "12abc"] {
        assert_rejected(
            &format!("Operand::Text({input:?})"),
            Operand::Text(input),
            MESSAGE,
        );
    }
}

/// Wissenschaftliche Notation ist kein akzeptiertes Eingabeformat:
/// Festkomma ohne wissenschaftliche Notation (docs/SPECS.md Abschnitt 2).
/// "1e12" ist strukturell ungültig, keine Bereichsprüfung.
#[test]
fn scientific_notation_is_not_an_accepted_format() {
    const MESSAGE: &str = "Der Operand ist keine gültige Dezimalzahl.";
    for input in ["1e12", "1E12"] {
        assert_rejected(
            &format!("Operand::Text({input:?})"),
            Operand::Text(input),
            MESSAGE,
        );
    }
}

/// NaN und Infinity in allen Schreibweisen (case-insensitiv, auch
/// negatives inf) sind mit wörtlicher Meldung abgelehnt.
#[test]
fn non_finite_text_is_rejected_with_exact_message() {
    const MESSAGE: &str = "Nur endliche Dezimalzahlen sind erlaubt (kein NaN oder Infinity).";
    for input in [
        "NaN",
        "nan",
        "NAN",
        "nAn",
        "Infinity",
        "infinity",
        "INFINITY",
        "iNfInItY",
        "inf",
        "Inf",
        "INF",
        "-inf",
        "-Inf",
        "-INF",
    ] {
        assert_rejected(
            &format!("Operand::Text({input:?})"),
            Operand::Text(input),
            MESSAGE,
        );
    }
}

/// Review-Befund: Die NaN/Inf-Erkennung darf nicht auf Teilstrings
/// anschlagen. "banana" enthält "nan", "influence" enthält "inf" —
/// beides sind strukturell ungültige Strings, keine nicht endlichen
/// Werte. Zur Abgrenzung bleiben "NaN", "Infinity", "inf" und "-inf"
/// nicht endlich (siehe non_finite_text_is_rejected_with_exact_message).
#[test]
fn words_with_nan_or_inf_substrings_are_structurally_invalid() {
    const MESSAGE: &str = "Der Operand ist keine gültige Dezimalzahl.";
    for input in ["banana", "influence"] {
        assert_rejected(
            &format!("Operand::Text({input:?})"),
            Operand::Text(input),
            MESSAGE,
        );
    }
}

/// Elf oder mehr Nachkommastellen sind mit wörtlicher Meldung abgelehnt,
/// auch bei negativem Wert und bei führender Null.
#[test]
fn more_than_ten_fractional_digits_are_rejected_with_exact_message() {
    const MESSAGE: &str = "Maximal 10 Nachkommastellen sind erlaubt.";
    for input in ["1.12345678901", "-1.12345678901", "0.00000000001"] {
        assert_rejected(
            &format!("Operand::Text({input:?})"),
            Operand::Text(input),
            MESSAGE,
        );
    }
}

/// Grenzwert Nachkommastellen: genau zehn Stellen sind gültig (inklusiv).
/// Kanonische Darstellung ohne überflüssige Endnullen; `Display` muss
/// dieselbe Darstellung liefern wie `to_canonical_string`.
#[test]
fn ten_fractional_digits_are_accepted() {
    let cases = [
        ("1.1234567890", "1.123456789"),
        ("0.0000000001", "0.0000000001"),
        ("-2.0000000001", "-2.0000000001"),
    ];
    for (input, expected) in cases {
        let value = parse_ok(&format!("Operand::Text({input:?})"), Operand::Text(input));
        assert_eq!(
            value.to_canonical_string(),
            expected,
            "to_canonical_string für Eingabe {input:?}"
        );
        assert_eq!(value.to_string(), expected, "Display für Eingabe {input:?}");
    }
}

/// Betrag größer als 1e12 ist mit wörtlicher Meldung abgelehnt, positiv
/// wie negativ. Auch ein Betrag knapp über 1e12 durch Nachkommastellen
/// ("1000000000000.0000000001") überschreitet die Grenze.
#[test]
fn magnitude_above_limit_is_rejected_with_exact_message() {
    const MESSAGE: &str = "Der Betrag darf 1e12 nicht überschreiten.";
    for input in [
        "1000000000001",
        "-1000000000001",
        "1000000000000.0000000001",
    ] {
        assert_rejected(
            &format!("Operand::Text({input:?})"),
            Operand::Text(input),
            MESSAGE,
        );
    }
}

/// Grenzwert Betrag: genau 1e12 und -1e12 sind gültig (inklusiver
/// Bereich [-1e12, 1e12]).
#[test]
fn magnitude_at_limit_is_accepted() {
    for input in ["1000000000000", "-1000000000000"] {
        let value = parse_ok(&format!("Operand::Text({input:?})"), Operand::Text(input));
        assert_eq!(
            value.to_canonical_string(),
            input,
            "to_canonical_string für Eingabe {input:?}"
        );
        assert_eq!(value.to_string(), input, "Display für Eingabe {input:?}");
    }
}

/// Skalenabhängige Bereichsgrenze: Die Betragsprüfung gilt dem Wert,
/// nicht der Ziffernzahl. "1000000000000.0000000000" ist exakt 1e12
/// (Ok, kanonisch "1000000000000"); "1000000000000.0000000001" liegt
/// knapp darüber und ist mit wörtlicher Meldung abzulehnen.
#[test]
fn magnitude_limit_is_scale_independent() {
    let ok_input = "1000000000000.0000000000";
    let value = parse_ok(
        &format!("Operand::Text({ok_input:?})"),
        Operand::Text(ok_input),
    );
    assert_eq!(
        value.to_canonical_string(),
        "1000000000000",
        "to_canonical_string für Eingabe {ok_input:?}"
    );
    assert_eq!(
        value.to_string(),
        "1000000000000",
        "Display für Eingabe {ok_input:?}"
    );

    let err_input = "1000000000000.0000000001";
    assert_rejected(
        &format!("Operand::Text({err_input:?})"),
        Operand::Text(err_input),
        "Der Betrag darf 1e12 nicht überschreiten.",
    );
}

/// Gültige Textoperanden werden geparst und kanonisch dargestellt:
/// keine führenden Nullen, keine überflüssigen Endnullen, negative Null
/// als "0" (docs/SPECS.md Abschnitt 2).
#[test]
fn valid_text_is_parsed_canonically() {
    let cases = [
        ("1.5", "1.5"),
        ("0012.500", "12.5"),
        ("-0", "0"),
        ("0.10", "0.1"),
    ];
    for (input, expected) in cases {
        let value = parse_ok(&format!("Operand::Text({input:?})"), Operand::Text(input));
        assert_eq!(
            value.to_canonical_string(),
            expected,
            "to_canonical_string für Eingabe {input:?}"
        );
        assert_eq!(value.to_string(), expected, "Display für Eingabe {input:?}");
    }
}

/// Ein gültiges Operatorsymbol muss parsebar sein. Ein Fehler bricht den
/// Test mit Eingabe und Meldung ab.
fn operator_ok(input: &str) -> Operator {
    match Operator::parse(input) {
        Ok(op) => op,
        Err(err) => panic!("Operator::parse({input:?}) fehlgeschlagen: {err}"),
    }
}

/// Genau die vier Symbole aus dem Vertrag werden auf die passenden
/// Enum-Varianten abgebildet.
#[test]
fn operator_parse_accepts_the_four_symbols() {
    assert!(
        matches!(operator_ok("+"), Operator::Add),
        "\"+\" muss Operator::Add ergeben"
    );
    assert!(
        matches!(operator_ok("-"), Operator::Sub),
        "\"-\" muss Operator::Sub ergeben"
    );
    assert!(
        matches!(operator_ok("*"), Operator::Mul),
        "\"*\" muss Operator::Mul ergeben"
    );
    assert!(
        matches!(operator_ok("/"), Operator::Div),
        "\"/\" muss Operator::Div ergeben"
    );
}

/// Alles andere als die vier Symbole ist ein Fehler (kein exakter
/// Fehlertext gefordert). Kein stilles Fallback auf einen Standardoperator.
#[test]
fn operator_parse_rejects_everything_else() {
    for input in ["", "x", "++", "**", "%", "^", "add", "1", " +"] {
        if Operator::parse(input).is_ok() {
            panic!("Operator::parse({input:?}) hätte fehlschlagen müssen");
        }
    }
}

/// Parst einen für den Test gültigen Dezimalstring über den bestehenden
/// `Decimal::parse`-Vertrag. Ein Parse-Fehler bricht den Test mit Eingabe
/// und Meldung ab (kein stilles Fallback, kein `unwrap` wegen Debug).
fn dec(input: &str) -> Decimal {
    Decimal::parse(input)
        .unwrap_or_else(|err| panic!("Decimal::parse({input:?}) fehlgeschlagen: {err}"))
}

/// Division durch negative Null ist abgelehnt (bestehender `div`-Vertrag,
/// docs/SPECS.md Abschnitt 2). "-0" ist als Operand gültig; die Meldung
/// muss wörtlich der Spezifikation entsprechen.
#[test]
fn division_by_negative_zero_is_rejected_with_exact_message() {
    const MESSAGE: &str = "Null ist als Divisor nicht erlaubt.";
    let err = match dec("1").div(&dec("-0")) {
        Err(err) => err,
        Ok(value) => panic!(
            "Division durch -0 hätte fehlschlagen müssen, ergab aber {}",
            value.to_canonical_string()
        ),
    };
    assert_eq!(
        err.to_string(),
        MESSAGE,
        "Fehlermeldung für Divisor \"-0\""
    );
}
