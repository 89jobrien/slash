//! Splits Slash source outside parentheses and classifies commands, operators, and values.

use crate::parser::errors::{LimitKind, ParseError};
use crate::parser::segment::{segment, Segment};
use crate::parser::span::Span;
use crate::parser::ParseLimits;

/// A classified token produced by the lexer.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// A slash-command token, e.g. `"/Build.target(release)!"`
    Command(String),
    /// `|`
    Pipe,
    /// `|&`
    PipeErr,
    /// `&&`
    And,
    /// `||`
    Or,
    /// `>`
    Redirect,
    /// `>>`
    Append,
    /// Any other token (redirection target, bare word, standalone `!`, etc.)
    Word(String),
    /// A standalone variable reference: `$FOO` or `${FOO}`.
    VarRef(String),
    /// A token containing mixed literal text and variable references.
    Interpolated(Vec<Segment>),
}

/// A token plus its byte span in the source.
#[derive(Debug, Clone, PartialEq)]
pub struct SpannedToken {
    pub token: Token,
    pub span: Span,
}

/// Tokenize input, splitting on whitespace but respecting balanced parentheses.
///
/// Content inside `(...)` is kept as a single token even if it contains spaces.
/// This allows `/echo(hello world)` to remain one token.
pub fn lex(input: &str) -> Result<Vec<SpannedToken>, ParseError> {
    lex_with_limits(input, &ParseLimits::default())
}

/// Tokenize with explicit [`ParseLimits`] (paren depth enforced).
pub fn lex_with_limits(input: &str, limits: &ParseLimits) -> Result<Vec<SpannedToken>, ParseError> {
    let raw_tokens = split_respecting_parens(input, limits.max_paren_depth)?;
    raw_tokens
        .into_iter()
        .map(|(s, span)| {
            classify(&s)
                .map(|token| SpannedToken { token, span })
                .map_err(|e| offset_classify_error(e, span.start))
        })
        .collect()
}

/// `classify` error spans (from `segment`) are relative to the token text;
/// shift them by the token's source offset.
fn offset_classify_error(err: ParseError, by: usize) -> ParseError {
    match err {
        ParseError::UnclosedVariable { token, span } => ParseError::UnclosedVariable {
            token,
            span: Span::new(span.start + by, span.end + by),
        },
        other => other,
    }
}

fn classify(s: &str) -> Result<Token, ParseError> {
    match s {
        "|" => Ok(Token::Pipe),
        "|&" => Ok(Token::PipeErr),
        "&&" => Ok(Token::And),
        "||" => Ok(Token::Or),
        ">" => Ok(Token::Redirect),
        ">>" => Ok(Token::Append),
        _ if s.starts_with('/') => Ok(Token::Command(s.to_string())),
        _ if s.contains('$') => {
            let mut segments = segment(s)?;
            if segments.len() == 1 {
                match segments.remove(0) {
                    Segment::VarRef(key) => Ok(Token::VarRef(key)),
                    Segment::Literal(lit) => Ok(Token::Word(lit)),
                }
            } else {
                Ok(Token::Interpolated(segments))
            }
        }
        _ => Ok(Token::Word(s.to_string())),
    }
}

/// Split on ASCII whitespace, but keep content inside balanced `()` together.
///
/// Returns each raw token with its byte span. Errors when paren depth
/// exceeds `max_depth`.
fn split_respecting_parens(
    input: &str,
    max_depth: usize,
) -> Result<Vec<(String, Span)>, ParseError> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut start: Option<usize> = None;
    let mut depth: usize = 0;

    for (i, ch) in input.char_indices() {
        match ch {
            '(' => {
                depth += 1;
                if depth > max_depth {
                    return Err(ParseError::LimitExceeded {
                        kind: LimitKind::ParenDepth,
                        span: Span::new(i, i + 1),
                    });
                }
                start.get_or_insert(i);
                current.push(ch);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                start.get_or_insert(i);
                current.push(ch);
            }
            c if c.is_ascii_whitespace() && depth == 0 => {
                if let Some(s) = start.take() {
                    tokens.push((std::mem::take(&mut current), Span::new(s, i)));
                }
            }
            _ => {
                start.get_or_insert(i);
                current.push(ch);
            }
        }
    }

    if let Some(s) = start {
        tokens.push((current, Span::new(s, input.len())));
    }

    Ok(tokens)
}
