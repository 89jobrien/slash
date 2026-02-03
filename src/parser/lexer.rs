use crate::parser::errors::ParseError;

pub fn lex(input: &str) -> Result<Vec<String>, ParseError> {
    Ok(input.split_whitespace().map(|s| s.to_string()).collect())
}
