//! Rechenoperator des Domänenkerns.

use crate::error::CalcError;

/// Einer der vier unterstützten Rechenoperatoren.
pub enum Operator {
    /// Addition (`+`).
    Add,
    /// Subtraktion (`-`).
    Sub,
    /// Multiplikation (`*`).
    Mul,
    /// Division (`/`).
    Div,
}

impl Operator {
    /// Parst eines der vier Operatorsymbole `+`, `-`, `*`, `/`.
    ///
    /// Jede andere Eingabe wird abgelehnt; es gibt kein stilles Fallback auf
    /// einen Standardoperator.
    pub fn parse(input: &str) -> Result<Operator, CalcError> {
        match input {
            "+" => Ok(Operator::Add),
            "-" => Ok(Operator::Sub),
            "*" => Ok(Operator::Mul),
            "/" => Ok(Operator::Div),
            _ => Err(CalcError::InvalidOperator),
        }
    }
}
