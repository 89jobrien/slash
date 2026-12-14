//! Defines errors for invalid command syntax and pipeline structure.

use crate::parser::span::Span;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum ParseError {
    #[error("invalid bang suffix at bytes {span}: {token:?} (use ! / !! / !!! as a trailing suffix, not a standalone token)")]
    InvalidBang { token: String, span: Span },

    #[error("digits not allowed in command name at bytes {span}: {token:?} (only /test-family commands may contain digits)")]
    InvalidDigits { token: String, span: Span },

    #[error("missing operator at bytes {span}: {token:?} (two commands in sequence require | / |& / && / ||)")]
    MissingOperator { token: String, span: Span },

    #[error("invalid redirection at bytes {span}: {token:?}")]
    InvalidRedirection { token: String, span: Span },

    /// Malformed builder-chain syntax (e.g. unmatched parentheses).
    #[error(
        "malformed builder chain at bytes {span}: {token:?} (check for unmatched parentheses)"
    )]
    MalformedChain { token: String, span: Span },

    /// Invalid suffix combination (e.g. `??`).
    #[error("invalid suffix at bytes {span}: {token:?} (double ?? is not allowed)")]
    InvalidSuffix { token: String, span: Span },

    /// Unclosed `${...}` variable reference.
    #[error("unclosed variable reference at bytes {span}: {token:?} (${{ requires a closing }})")]
    UnclosedVariable { token: String, span: Span },

    /// The program contains no commands.
    #[error("empty program at bytes {span}: no commands to run")]
    EmptyProgram { span: Span },

    /// A command token normalized to an empty name (e.g. `/`, `/_`, `/--`).
    #[error("command token has an empty name at bytes {span}: {token:?}")]
    EmptyCommandName { token: String, span: Span },

    /// Input ends with a dangling operator (`|`, `|&`, `&&`, `||`).
    #[error("trailing operator at bytes {span}: {token:?} (nothing follows the operator)")]
    TrailingOperator { token: String, span: Span },

    /// A parser resource limit was exceeded.
    #[error("parser limit exceeded ({kind:?}) at bytes {span}")]
    LimitExceeded { kind: LimitKind, span: Span },
}

/// Which parser resource limit was exceeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitKind {
    /// Source byte length.
    SourceBytes,
    /// Token count.
    Tokens,
    /// Pipeline count.
    Pipelines,
    /// Commands within a single pipeline.
    CommandsPerPipeline,
    /// Parentheses nesting depth.
    ParenDepth,
}

impl ParseError {
    /// Byte span of the offending token in the source.
    pub fn span(&self) -> Span {
        match self {
            Self::InvalidBang { span, .. }
            | Self::InvalidDigits { span, .. }
            | Self::MissingOperator { span, .. }
            | Self::InvalidRedirection { span, .. }
            | Self::MalformedChain { span, .. }
            | Self::InvalidSuffix { span, .. }
            | Self::UnclosedVariable { span, .. }
            | Self::EmptyProgram { span, .. }
            | Self::EmptyCommandName { span, .. }
            | Self::TrailingOperator { span, .. }
            | Self::LimitExceeded { span, .. } => *span,
        }
    }

    /// Offending token text, where the variant carries one.
    pub fn token(&self) -> Option<&str> {
        match self {
            Self::InvalidBang { token, .. }
            | Self::InvalidDigits { token, .. }
            | Self::MissingOperator { token, .. }
            | Self::InvalidRedirection { token, .. }
            | Self::MalformedChain { token, .. }
            | Self::InvalidSuffix { token, .. }
            | Self::UnclosedVariable { token, .. }
            | Self::EmptyCommandName { token, .. }
            | Self::TrailingOperator { token, .. } => Some(token),
            Self::EmptyProgram { .. } | Self::LimitExceeded { .. } => None,
        }
    }
}
