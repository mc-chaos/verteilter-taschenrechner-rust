//! Regressionsfälle zur Rundung und Formatierung des `Decimal` (TASK-13,
//! Devil-Auflagen). Die Division rundet genau einmal an der elften
//! Nachkommastelle mit vorzeichenbehaftetem `ROUND_HALF_UP` (Ties von Null
//! weg); große Werte werden ohne wissenschaftliche Notation ausgegeben.

use calc_core::Decimal;

fn dec(input: &str) -> Decimal {
    Decimal::parse(input).unwrap()
}

fn div(a: &str, b: &str) -> String {
    dec(a).div(&dec(b)).unwrap().to_canonical_string()
}

/// Einmalige Rundung an der elften Nachkommastelle, auch bei negativen Ties.
#[test]
fn division_rounds_once_half_up_away_from_zero() {
    let cases = [
        ("2", "3", "0.6666666667"),
        ("1", "7", "0.1428571429"),
        ("-0.0000000001", "2", "-0.0000000001"),
        ("0.0000000001", "2", "0.0000000001"),
        ("0.2469135781", "2", "0.1234567891"),
    ];
    for (a, b, expected) in cases {
        assert_eq!(div(a, b), expected, "{a} / {b}");
    }
}

/// Große exakte Quotienten bleiben Festkomma ohne wissenschaftliche Notation.
///
/// `999999999999.9999999999 / 0.0000000001` ergibt exakt `10^22 - 1`, also
/// 22 Neunen ohne Nachkommastellen (der Faktor `10^-10` kürzt sich heraus).
#[test]
fn division_large_values_stay_fixed_point() {
    let cases = [
        (
            "999999999999.9999999999",
            "0.0000000001",
            "9999999999999999999999",
        ),
        ("1000000000000", "0.0000000001", "10000000000000000000000"),
    ];
    for (a, b, expected) in cases {
        assert_eq!(div(a, b), expected, "{a} / {b}");
    }
}

/// Kanonische Darstellung kürzt führende Nullen, Endnullen und leere
/// Bruchteile.
#[test]
fn canonical_representation_strips_redundant_digits() {
    assert_eq!(dec("0012.500").to_canonical_string(), "12.5");
    assert_eq!(dec("0.000").to_canonical_string(), "0");
}
