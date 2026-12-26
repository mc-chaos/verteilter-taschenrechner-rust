//! Dezimaltyp auf Basis von `num-bigint` mit exakter Arithmetik.
//!
//! Der Wert eines `Decimal` ist `mantissa / 10^scale`. Addition, Subtraktion
//! und Multiplikation sind exakt. Die Division rechnet exakt über `BigInt` und
//! rundet das Ergebnis einmalig auf zehn Nachkommastellen mit `ROUND_HALF_UP`.
//! Die Ausgabe ist Festkomma ohne wissenschaftliche Notation, ohne
//! überflüssige Endnullen und normalisiert negative Null zu `"0"`.

use std::fmt;

use num_bigint::{BigInt, Sign};

use crate::error::CalcError;
use crate::operand::Operand;

/// Zielskala der Ergebnis-Quantisierung (zehn Nachkommastellen).
const TARGET_SCALE: u32 = 10;

/// Festkomma-Dezimalzahl mit Mantisse (`BigInt`) und Skala (`u32`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decimal {
    mantissa: BigInt,
    scale: u32,
}

impl Decimal {
    /// Parst einen Dezimalstring ohne wissenschaftliche Notation.
    ///
    /// Erlaubt sind Vorzeichen, Ziffern und höchstens ein Dezimalpunkt. Ein
    /// führender Dezimalpunkt mit Ziffern danach (`.5`) ist zulässig. `NaN`
    /// und `Inf`/`Infinity` werden abgelehnt.
    pub fn parse(input: &str) -> Result<Decimal, CalcError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(CalcError::InvalidNumber);
        }

        let lower = input.to_ascii_lowercase();
        if is_non_finite_token(&lower) {
            return Err(CalcError::InvalidNumber);
        }

        let (negative, rest) = match input.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => match input.strip_prefix('+') {
                Some(rest) => (false, rest),
                None => (false, input),
            },
        };

        let (int_part, frac_part) = match rest.split_once('.') {
            Some((int, frac)) => (int, frac),
            None => (rest, ""),
        };

        if int_part.is_empty() && frac_part.is_empty() {
            return Err(CalcError::InvalidNumber);
        }
        if !int_part.bytes().all(|b| b.is_ascii_digit())
            || !frac_part.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(CalcError::InvalidNumber);
        }

        let mut digits = String::with_capacity(int_part.len() + frac_part.len() + 1);
        if int_part.is_empty() {
            digits.push('0');
        }
        digits.push_str(int_part);
        digits.push_str(frac_part);

        let scale = frac_part.len() as u32;
        let mut mantissa =
            BigInt::parse_bytes(digits.as_bytes(), 10).ok_or(CalcError::InvalidNumber)?;
        if negative {
            mantissa = -mantissa;
        }
        Ok(Decimal { mantissa, scale })
    }

    /// Parst einen Operanden aus dem neutralen `Operand`-Vertrag.
    ///
    /// Boolesche und nicht unterstützte Eingabetypen werden abgelehnt.
    /// Textoperanden durchlaufen zusätzlich Struktur-, Nicht-Endlichkeits-,
    /// Nachkommastellen- und Bereichsvalidierung mit den verifizierten
    /// Meldungen aus `docs/SPECS.md` Abschnitt 2.
    pub fn parse_operand(operand: Operand<'_>) -> Result<Decimal, CalcError> {
        match operand {
            Operand::Bool(_) => Err(CalcError::BoolOperand),
            Operand::Unsupported => Err(CalcError::UnsupportedOperand),
            Operand::Text(text) => Self::parse_operand_text(text),
        }
    }

    /// Struktur- und Bereichsvalidierung eines Textoperanden.
    ///
    /// Die Nicht-Endlichkeitsprüfung läuft vor der Strukturprüfung, damit
    /// `NaN`/`Inf` nicht als „ungültige Dezimalzahl“ fehlklassifiziert
    /// werden. Genau zehn Nachkommastellen und der Betrag genau `1e12` sind
    /// gültig (inklusiver Bereich `[-1e12, 1e12]`).
    fn parse_operand_text(input: &str) -> Result<Decimal, CalcError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(CalcError::InvalidNumber);
        }

        let lower = input.to_ascii_lowercase();
        if is_non_finite_token(&lower) {
            return Err(CalcError::NonFinite);
        }

        let (negative, rest) = match input.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => match input.strip_prefix('+') {
                Some(rest) => (false, rest),
                None => (false, input),
            },
        };

        let (int_part, frac_part) = match rest.split_once('.') {
            Some((int, frac)) => (int, frac),
            None => (rest, ""),
        };

        if int_part.is_empty() && frac_part.is_empty() {
            return Err(CalcError::InvalidNumber);
        }
        if !int_part.bytes().all(|b| b.is_ascii_digit())
            || !frac_part.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(CalcError::InvalidNumber);
        }

        if frac_part.len() > TARGET_SCALE as usize {
            return Err(CalcError::TooManyFractionalDigits);
        }

        let mut digits = String::with_capacity(int_part.len() + frac_part.len() + 1);
        if int_part.is_empty() {
            digits.push('0');
        }
        digits.push_str(int_part);
        digits.push_str(frac_part);

        let scale = frac_part.len() as u32;
        let mut mantissa =
            BigInt::parse_bytes(digits.as_bytes(), 10).ok_or(CalcError::InvalidNumber)?;
        if negative {
            mantissa = -mantissa;
        }

        let limit = pow10(12u32 + scale);
        if mantissa.magnitude().cmp(limit.magnitude()) == std::cmp::Ordering::Greater {
            return Err(CalcError::MagnitudeExceeded);
        }

        Ok(Decimal { mantissa, scale })
    }

    /// Exakte Addition.
    pub fn add(&self, other: &Decimal) -> Decimal {
        let scale = self.scale.max(other.scale);
        let a = self.rescale(scale);
        let b = other.rescale(scale);
        Decimal {
            mantissa: a + b,
            scale,
        }
    }

    /// Exakte Subtraktion.
    pub fn sub(&self, other: &Decimal) -> Decimal {
        let scale = self.scale.max(other.scale);
        let a = self.rescale(scale);
        let b = other.rescale(scale);
        Decimal {
            mantissa: a - b,
            scale,
        }
    }

    /// Exakte Multiplikation.
    pub fn mul(&self, other: &Decimal) -> Decimal {
        Decimal {
            mantissa: &self.mantissa * &other.mantissa,
            scale: self.scale + other.scale,
        }
    }

    /// Prüft, ob der Wert Null ist (auch negative Null).
    ///
    /// Die Mantisse trägt das Vorzeichen; jede Null-Variante (`0`, `0.0`,
    /// `-0`, …) hat `Sign::NoSign`.
    pub fn is_zero(&self) -> bool {
        self.mantissa.sign() == Sign::NoSign
    }

    /// Division, einmalig auf zehn Nachkommastellen gerundet.
    ///
    /// Der Quotient wird exakt über `BigInt` berechnet und an der elften
    /// Nachkommastelle mit `ROUND_HALF_UP` (Ties von Null weg) gerundet. Ein
    /// Divisor mit Wert Null (auch negative Null) wird als Fehler abgelehnt.
    pub fn div(&self, other: &Decimal) -> Result<Decimal, CalcError> {
        if other.is_zero() {
            return Err(CalcError::DivisionByZero);
        }

        // value = self.mantissa * 10^other.scale / (other.mantissa * 10^self.scale)
        let mut numerator = &self.mantissa * pow10(other.scale);
        let denominator = &other.mantissa * pow10(self.scale);
        numerator *= pow10(TARGET_SCALE);

        let mantissa = round_divide(&numerator, &denominator);
        Ok(Decimal {
            mantissa,
            scale: TARGET_SCALE,
        })
    }

    /// Quantisiert auf zehn Nachkommastellen mit `ROUND_HALF_UP`.
    ///
    /// `ROUND_HALF_UP` rundet an der Halb-Grenze von Null weg, auch bei
    /// negativen Werten.
    pub fn quantize(&self) -> Decimal {
        if self.scale == TARGET_SCALE {
            return self.clone();
        }
        if self.scale < TARGET_SCALE {
            return Decimal {
                mantissa: &self.mantissa * pow10(TARGET_SCALE - self.scale),
                scale: TARGET_SCALE,
            };
        }
        Decimal {
            mantissa: round_divide(&self.mantissa, &pow10(self.scale - TARGET_SCALE)),
            scale: TARGET_SCALE,
        }
    }

    /// Kanonische Festkommadarstellung: keine überflüssigen Endnullen, keine
    /// wissenschaftliche Notation, negative Null als `"0"`.
    pub fn to_canonical_string(&self) -> String {
        let negative = self.mantissa.sign() == Sign::Minus;
        let digits = self.mantissa.magnitude().to_str_radix(10);
        let scale = self.scale as usize;

        let result = if scale == 0 {
            digits
        } else if digits.len() > scale {
            let split = digits.len() - scale;
            let int_part = digits[..split].trim_start_matches('0');
            let frac_part = digits[split..].trim_end_matches('0');
            match (int_part.is_empty(), frac_part.is_empty()) {
                (true, true) => "0".to_string(),
                (true, false) => format!("0.{}", frac_part),
                (false, true) => int_part.to_string(),
                (false, false) => format!("{}.{}", int_part, frac_part),
            }
        } else {
            let padded = format!("{:0>width$}", digits, width = scale);
            let frac_part = padded.trim_end_matches('0');
            if frac_part.is_empty() {
                "0".to_string()
            } else {
                format!("0.{}", frac_part)
            }
        };

        if negative && result != "0" {
            format!("-{}", result)
        } else {
            result
        }
    }

    /// Mantisse auf eine gemeinsame Zielskala umrechnen.
    fn rescale(&self, target: u32) -> BigInt {
        &self.mantissa * pow10(target - self.scale)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_canonical_string())
    }
}

/// Erkennt nicht-endliche Tokens (`nan`, `inf`, `infinity`) exakt und
/// case-insensitive nach einem optionalen führenden Vorzeichen.
///
/// Anders als eine bloße `contains`-Prüfung trifft dies keine Wörter wie
/// `banana` oder `influence`, die die Teilstrings lediglich enthalten. Die
/// Eingabe muss bereits getrimmt und kleingeschrieben sein.
fn is_non_finite_token(lower: &str) -> bool {
    let rest = lower
        .strip_prefix('-')
        .or_else(|| lower.strip_prefix('+'))
        .unwrap_or(lower);
    matches!(rest, "nan" | "inf" | "infinity")
}

/// Zehnerpotenz als `BigInt`.
fn pow10(exp: u32) -> BigInt {
    let mut result = BigInt::from(1u8);
    let ten = BigInt::from(10u8);
    for _ in 0..exp {
        result *= &ten;
    }
    result
}

/// Division mit Rundung von Null weg an der Halb-Grenze (`ROUND_HALF_UP`).
///
/// Der Divisor darf nicht Null sein. Die Rundung berücksichtigt das
/// Vorzeichen des Quotienten, damit bei negativen Ergebnissen ebenfalls von
/// Null weg gerundet wird.
fn round_divide(num: &BigInt, den: &BigInt) -> BigInt {
    let quotient = num / den;
    let remainder = num % den;
    let twice = remainder.magnitude().clone() * 2u8;
    let den_abs = den.magnitude().clone();
    if twice >= den_abs {
        let result_negative = (num.sign() == Sign::Minus) != (den.sign() == Sign::Minus);
        if result_negative {
            quotient - 1
        } else {
            quotient + 1
        }
    } else {
        quotient
    }
}
