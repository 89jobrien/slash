//! Splits Slash source outside parentheses and classifies commands, operators, and values.

use crate::parser::errors::ParseError;
use crate::parser::segment::{segment, Segment};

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

/// Tokenize input, splitting on whitespace but respecting balanced parentheses.
///
/// Content inside `(...)` is kept as a single token even if it contains spaces.
/// This allows `/echo(hello world)` to remain one token.
pub fn lex(input: &str) -> Result<Vec<Token>, ParseError> {
    let raw_tokens = split_respecting_parens(input);
    raw_tokens.into_iter().map(|s| classify(&s)).collect()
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
                    Segment::PrevOutput => Ok(Token::Interpolated(vec![Segment::PrevOutput])),
                }
            } else {
                Ok(Token::Interpolated(segments))
            }
        }
        _ => Ok(Token::Word(s.to_string())),
    }
}

/// Split on ASCII whitespace, but keep content inside balanced `()` together.
fn split_respecting_parens(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut depth: usize = 0;

    for ch in input.chars() {
        match ch {
            '(' => {
                depth += 1;
                current.push(ch);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                current.push(ch);
            }
            c if c.is_ascii_whitespace() && depth == 0 => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => {
                current.push(ch);
            }
        }
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
}
