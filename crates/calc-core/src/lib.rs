//! Domänenkern `calc_core`: Dezimaltyp, Fehler und Grundrechenarten.

mod decimal;
mod error;
mod operand;
mod operator;
pub mod otel;
pub mod otlp;
pub mod percentile;
pub mod redis_stream;
pub mod soap;
pub mod telemetry;

pub use decimal::Decimal;
pub use error::{CalcError, DIVISION_BY_ZERO_MESSAGE};
pub use operand::Operand;
pub use operator::Operator;
