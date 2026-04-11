#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    NotImplemented,
    InvalidBang,
    InvalidDigits,
    MissingOperator,
    InvalidRedirection,
    /// Malformed builder-chain syntax (e.g. unmatched parentheses).
    MalformedChain,
    /// Invalid suffix combination (e.g. `??`).
    InvalidSuffix,
}
