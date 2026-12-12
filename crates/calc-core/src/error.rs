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
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::DivisionByZero => f.write_str("Null ist als Divisor nicht erlaubt."),
            CalcError::InvalidNumber => f.write_str("Der Operand ist keine gültige Dezimalzahl."),
        }
    }
}

impl std::error::Error for CalcError {}
