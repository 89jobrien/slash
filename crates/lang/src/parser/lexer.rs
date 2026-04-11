use crate::parser::errors::ParseError;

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
}

pub fn lex(input: &str) -> Result<Vec<Token>, ParseError> {
    let tokens = input
        .split_whitespace()
        .map(|s| match s {
            "|" => Token::Pipe,
            "|&" => Token::PipeErr,
            "&&" => Token::And,
            "||" => Token::Or,
            ">" => Token::Redirect,
            ">>" => Token::Append,
            _ if s.starts_with('/') => Token::Command(s.to_string()),
            _ => Token::Word(s.to_string()),
        })
        .collect();
    Ok(tokens)
}
