//! Fachliche Fehlertypen des Domänenkerns `calc_core`.

use std::fmt;

/// Fehler der Dezimalarithmetik und Operandenvalidierung.
///
/// Der Vertrag garantiert `Display` (deutsche Meldung), nicht `Debug`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    /// Division durch positive oder negative Null.
    DivisionByZero,
    /// Eingabe ist keine gültige Dezimalzahl.
    InvalidNumber,
    /// Boolescher Wert als Operand.
    BoolOperand,
    /// Inkompatibler Eingabetyp als Operand.
    UnsupportedOperand,
    /// Nicht endlicher Wert (NaN, Inf/Infinity) als Operand.
    NonFinite,
    /// Mehr als zehn Nachkommastellen.
    TooManyFractionalDigits,
    /// Betrag größer als `1e12`.
    MagnitudeExceeded,
    /// Ungültiges Operatorsymbol.
    InvalidOperator,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::DivisionByZero => f.write_str("Null ist als Divisor nicht erlaubt."),
            CalcError::InvalidNumber => f.write_str("Der Operand ist keine gültige Dezimalzahl."),
            CalcError::BoolOperand => {
                f.write_str("Boolesche Werte sind als Operanden nicht erlaubt.")
            }
            CalcError::UnsupportedOperand => {
                f.write_str("Der Operand muss eine Zahl oder ein numerischer String sein.")
            }
            CalcError::NonFinite => {
                f.write_str("Nur endliche Dezimalzahlen sind erlaubt (kein NaN oder Infinity).")
            }
            CalcError::TooManyFractionalDigits => {
                f.write_str("Maximal 10 Nachkommastellen sind erlaubt.")
            }
            CalcError::MagnitudeExceeded => {
                f.write_str("Der Betrag darf 1e12 nicht überschreiten.")
            }
            CalcError::InvalidOperator => {
                f.write_str("Ungültiger Operator: erlaubt sind '+', '-', '*' und '/'.")
            }
        }
    }
}

impl std::error::Error for CalcError {}
