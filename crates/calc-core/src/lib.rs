//! Domänenkern `calc_core`: Dezimaltyp, Fehler und Grundrechenarten.

mod decimal;
mod error;
mod operand;
mod operator;
pub mod otel;
pub mod otlp;
pub mod soap;

pub use decimal::Decimal;
pub use error::CalcError;
pub use operand::Operand;
pub use operator::Operator;
