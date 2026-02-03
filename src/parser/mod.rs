use crate::parser::ast::{Pipeline, Program};
use crate::parser::errors::ParseError;

pub fn parse(_input: &str) -> Result<Program, ParseError> {
    Ok(Program {
        pipelines: vec![Pipeline {
            commands: vec![],
            operator: None,
        }],
    })
}

pub mod ast;
pub mod errors;
pub mod lexer;
pub mod normalize;
pub mod priority;
pub mod urgency;
