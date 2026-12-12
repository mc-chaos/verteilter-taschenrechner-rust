//! Neutraler Operandenvertrag der Validierungsschicht.

/// Ein dem Domänenkern übergebener Operand.
///
/// `Text` trägt einen Dezimalstring, `Bool` einen booleschen Wert und
/// `Unsupported` markiert jeden anderen inkompatiblen Eingabetyp. Der Kern
/// entscheidet ausschließlich anhand dieser Ausprägungen, ob der Operand
/// akzeptiert wird.
pub enum Operand<'a> {
    /// Dezimalwert als numerischer String.
    Text(&'a str),
    /// Boolescher Wert (wird als Operand abgelehnt).
    Bool(bool),
    /// Anderer, nicht numerischer Eingabetyp (wird abgelehnt).
    Unsupported,
}
