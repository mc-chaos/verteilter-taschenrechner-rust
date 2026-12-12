//! Validierte Berechnung des Backends (`calc_backend::domain`).
//!
//! `ValidatedCalculation` übernimmt einen strukturell geparsten
//! `SubmitCalculationRequest`, validiert Operanden und Operator fachlich und
//! bündelt die Rechnung mit der zugehörigen UUID. Die Validierungsmeldungen
//! stammen wörtlich aus dem Domänenkern `calc_core`.

use calc_core::soap::SubmitCalculationRequest;
use calc_core::{CalcError, Decimal, Operator};

/// Fachlich validierte, noch nicht ausgeführte Berechnung.
///
/// Die Felder sind öffentlich, damit Vertragsprüfungen und Fakes sie direkt
/// aufbauen können. `from_request` liefert genau dieselbe Form. Der Typ wird
/// ausschließlich als Wert durchgereicht; `Operator` ist im Kern bewusst ohne
/// `Clone`/`Debug`, daher verzichtet dieser Typ auf entsprechende Ableitungen.
pub struct ValidatedCalculation {
    /// UUID des Auftrags.
    pub calculation_id: String,
    /// Erster Operand als Dezimalzahl.
    pub operand_a: Decimal,
    /// Rechenoperator.
    pub operator: Operator,
    /// Zweiter Operand als Dezimalzahl.
    pub operand_b: Decimal,
}

impl ValidatedCalculation {
    /// Validiert einen `SubmitCalculationRequest` fachlich.
    ///
    /// Die Operanden durchlaufen die Operandenvalidierung des Kerns, der
    /// Operator wird geparst und eine Division durch Null wird mit der
    /// wörtlichen Meldung aus `docs/SPECS.md` Abschnitt 2 abgelehnt. Die UUID
    /// wurde bereits beim SOAP-Parsen geprüft und wird unverändert übernommen.
    pub fn from_request(request: &SubmitCalculationRequest) -> Result<Self, CalcError> {
        let operand_a = Decimal::parse_operand(calc_core::Operand::Text(&request.operand_a))?;
        let operand_b = Decimal::parse_operand(calc_core::Operand::Text(&request.operand_b))?;
        let operator = Operator::parse(&request.operator)?;

        if matches!(operator, Operator::Div) && is_zero(&operand_b) {
            return Err(CalcError::DivisionByZero);
        }

        Ok(Self {
            calculation_id: request.calculation_id.clone(),
            operand_a,
            operator,
            operand_b,
        })
    }

    /// Führt die Rechnung dezimal aus und quantisiert auf zehn Nachkommastellen.
    pub fn compute(&self) -> Result<Decimal, CalcError> {
        let result = match &self.operator {
            Operator::Add => self.operand_a.add(&self.operand_b),
            Operator::Sub => self.operand_a.sub(&self.operand_b),
            Operator::Mul => self.operand_a.mul(&self.operand_b),
            Operator::Div => self.operand_a.div(&self.operand_b)?,
        };
        Ok(result.quantize())
    }

    /// UUID des Auftrags.
    pub fn calculation_id(&self) -> &str {
        &self.calculation_id
    }

    /// Erster Operand.
    pub fn operand_a(&self) -> &Decimal {
        &self.operand_a
    }

    /// Rechenoperator.
    pub fn operator(&self) -> &Operator {
        &self.operator
    }

    /// Zweiter Operand.
    pub fn operand_b(&self) -> &Decimal {
        &self.operand_b
    }
}

/// Prüft, ob eine Dezimalzahl den Wert Null (auch negative Null) hat.
///
/// Die kanonische Festkommadarstellung normalisiert jede Null-Variante
/// (`0`, `0.0`, `-0`, …) zu `"0"`.
fn is_zero(value: &Decimal) -> bool {
    value.to_canonical_string() == "0"
}
