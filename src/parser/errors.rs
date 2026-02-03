#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    NotImplemented,
    InvalidBang,
    InvalidDigits,
    MissingOperator,
    InvalidRedirection,
}
