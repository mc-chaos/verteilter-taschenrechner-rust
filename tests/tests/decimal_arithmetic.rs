//! TASK-13: Dezimaltyp und Grundrechenarten in `calc_core`.
//!
//! Roter Test gegen den API-Vertrag aus dem Task: `Decimal::parse`,
//! `add`/`sub`/`mul`, `div` (Err bei Divisor Null), `quantize` (zehn
//! Nachkommastellen, ROUND_HALF_UP), `to_canonical_string` und `Display`.
//! Die Erwartungen stammen aus docs/SPECS.md Abschnitt 2: Festkomma ohne
//! wissenschaftliche Notation und ohne überflüssige Endnullen, negative
//! Null als "0", Quantisierung mit ROUND_HALF_UP sowie die wörtliche
//! Fehlermeldung `Null ist als Divisor nicht erlaubt.`
//!
//! Bewusst keine `unwrap`/`expect_err` auf `Result<Decimal, CalcError>`:
//! Der Vertrag garantiert `Display`, nicht `Debug`. Fehler werden über
//! `Display` sichtbar gemacht, nie verschluckt.

use calc_core::{CalcError, Decimal};

/// Parst einen für den Test gültigen Dezimalstring. Ein Parse-Fehler
/// bricht den Test mit Eingabe und Meldung ab (kein stilles Fallback).
fn dec(input: &str) -> Decimal {
    Decimal::parse(input)
        .unwrap_or_else(|err| panic!("Decimal::parse({input:?}) fehlgeschlagen: {err}"))
}

/// Kanonische Darstellung: keine führenden Nullen, keine überflüssigen
/// Endnullen, negative Null als "0". `Display` muss dieselbe Darstellung
/// liefern wie `to_canonical_string`.
#[test]
fn canonical_string_representation() {
    let cases = [
        ("100", "100"),
        ("0.3", "0.3"),
        ("-12.5", "-12.5"),
        ("0.10", "0.1"),
        ("-0", "0"),
        ("0012.500", "12.5"),
    ];
    for (input, expected) in cases {
        let value = dec(input);
        assert_eq!(
            value.to_canonical_string(),
            expected,
            "to_canonical_string für Eingabe {input:?}"
        );
        assert_eq!(
            value.to_string(),
            expected,
            "Display für Eingabe {input:?}"
        );
    }
}

/// Dezimaladdition ist exakt: 0.1 + 0.2 = 0.3. Binäre Gleitkomma-Arithmetik
/// würde hier 0.30000000000000004 liefern und den Test brechen.
#[test]
fn addition_is_exact_decimal() {
    let sum = dec("0.1").add(&dec("0.2"));
    assert_eq!(sum.to_canonical_string(), "0.3");
}

/// Subtraktion mit negativem Ergebnis: 5 - 7.5 = -2.5.
#[test]
fn subtraction_can_go_negative() {
    let difference = dec("5").sub(&dec("7.5"));
    assert_eq!(difference.to_canonical_string(), "-2.5");
}

/// Multiplikation: 1.5 * 2 = 3, kanonisch ohne Endnullen ("3", nicht "3.0").
#[test]
fn multiplication_strips_trailing_zeros() {
    let product = dec("1.5").mul(&dec("2"));
    assert_eq!(product.to_canonical_string(), "3");
}

/// Divisionsergebnisse werden auf zehn Nachkommastellen mit ROUND_HALF_UP
/// quantisiert. Ob `div` selbst quantisiert oder der Aufrufer, ist
/// Implementierungsdetail; geprüft wird das quantisierte Ergebnis.
/// 1/7 rundet an der Grenze ...28|57... auf ...29 auf.
#[test]
fn division_quantizes_to_ten_places_half_up() {
    let cases = [
        ("1", "3", "0.3333333333"),
        ("2", "3", "0.6666666667"),
        ("1", "7", "0.1428571429"),
    ];
    for (a, b, expected) in cases {
        let quotient = dec(a)
            .div(&dec(b))
            .unwrap_or_else(|err| panic!("{a} / {b} fehlgeschlagen: {err}"));
        assert_eq!(
            quotient.quantize().to_canonical_string(),
            expected,
            "quantisiertes Ergebnis von {a} / {b}"
        );
    }
}

/// Division durch positive und negative Null ist abgelehnt. Die Meldung
/// muss wörtlich der Spezifikation entsprechen, nicht nur ein Err sein.
#[test]
fn division_by_zero_is_rejected_with_exact_message() {
    const MESSAGE: &str = "Null ist als Divisor nicht erlaubt.";
    for divisor in ["0", "-0"] {
        let err: CalcError = match dec("1").div(&dec(divisor)) {
            Err(err) => err,
            Ok(value) => panic!(
                "Division durch {divisor:?} hätte fehlschlagen müssen, ergab aber {}",
                value.to_canonical_string()
            ),
        };
        assert_eq!(
            err.to_string(),
            MESSAGE,
            "Fehlermeldung für Divisor {divisor:?}"
        );
    }
}

/// ROUND_HALF_UP an der exakten Zehntel-Grenze: elfte Nachkommastelle ist
/// eine 5 ohne weitere Ziffern. HALF_UP rundet von der Null weg.
/// HALF_EVEN würde 1.0000000000 liefern (gerade), Rundung Richtung +inf
/// würde -1.0000000000 liefern; beides bricht diesen Test.
#[test]
fn quantize_rounds_half_up_away_from_zero_at_tie() {
    let positive = dec("1.00000000005").quantize();
    assert_eq!(positive.to_canonical_string(), "1.0000000001");

    let negative = dec("-1.00000000005").quantize();
    assert_eq!(negative.to_canonical_string(), "-1.0000000001");
}

/// Null ist als Operand erlaubt, auch als erster Divisionsoperand
/// (docs/SPECS.md Abschnitt 2): `0 / 5`, `0 / -5` und `-0 / 5` ergeben `"0"`.
/// Abgelehnt ist nur ein Divisor mit Wert Null; dieser Fall ist bereits durch
/// `division_by_zero_is_rejected_with_exact_message` abgedeckt.
#[test]
fn zero_as_dividend_is_allowed() {
    for divisor in ["5", "-5", "0.0000000001"] {
        let quotient = dec("0")
            .div(&dec(divisor))
            .unwrap_or_else(|err| panic!("0 / {divisor} fehlgeschlagen: {err}"));
        assert_eq!(
            quotient.to_canonical_string(),
            "0",
            "kanonisches Ergebnis von 0 / {divisor}"
        );
    }

    let negative_zero = dec("-0")
        .div(&dec("5"))
        .unwrap_or_else(|err| panic!("-0 / 5 fehlgeschlagen: {err}"));
    assert_eq!(
        negative_zero.to_canonical_string(),
        "0",
        "negative Null wird als erster Divisionsoperand zu \"0\" normalisiert"
    );
}

/// Übertrag über den Dezimalpunkt bei großen Werten:
/// 999999999999.9999999999 + 0.0000000001 = 1000000000000, exakt und
/// innerhalb des inklusiven Bereichs [-1e12, 1e12].
#[test]
fn large_values_carry_across_decimal_point() {
    let sum = dec("999999999999.9999999999").add(&dec("0.0000000001"));
    assert_eq!(sum.to_canonical_string(), "1000000000000");
}
