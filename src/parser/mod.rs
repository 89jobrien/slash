use crate::parser::ast::{Command, Op, Pipeline, Program, Redirection};
use crate::parser::errors::ParseError;
use crate::parser::lexer::lex;
use crate::parser::normalize::{normalize_name, parse_test_id};
use crate::parser::priority::infer_priority;
use crate::parser::urgency::strip_urgency;

pub fn parse(input: &str) -> Result<Program, ParseError> {
    let tokens = lex(input)?;
    let mut pipelines: Vec<Pipeline> = Vec::new();
    let mut commands: Vec<Command> = Vec::new();
    let mut pipeline_closed = false;

    let mut i = 0;
    while i < tokens.len() {
        let token = tokens[i].as_str();

        if pipeline_closed && !is_and_or(token) {
            return Err(ParseError::InvalidRedirection);
        }

        // Standalone urgency tokens are invalid — urgency is a suffix on the command token
        if matches!(token, "!" | "!!" | "!!!") {
            return Err(ParseError::InvalidBang);
        }

        if let Some(op) = parse_operator(token) {
            if commands.is_empty() {
                return Err(ParseError::MissingOperator);
            }
            match op {
                Op::And | Op::Or => {
                    pipelines.push(Pipeline {
                        commands,
                        operator: Some(op),
                    });
                    commands = Vec::new();
                    pipeline_closed = false;
                }
                Op::Pipe | Op::PipeErr => {
                    if let Some(last) = commands.last_mut() {
                        if last.pipe.is_some() {
                            return Err(ParseError::MissingOperator);
                        }
                        last.pipe = Some(op);
                    }
                }
            }
            i += 1;
            continue;
        }

        if is_redirection(token) {
            if commands.is_empty() {
                return Err(ParseError::InvalidRedirection);
            }
            if i + 1 >= tokens.len() {
                return Err(ParseError::InvalidRedirection);
            }
            let target = tokens[i + 1].clone();
            if is_operator(&target) || is_redirection(&target) {
                return Err(ParseError::InvalidRedirection);
            }
            let redirect = if token == ">" {
                Redirection::Truncate(target)
            } else {
                Redirection::Append(target)
            };
            if let Some(last) = commands.last_mut() {
                last.redirect = Some(redirect);
            }
            pipeline_closed = true;
            i += 2;
            continue;
        }

        if !token.starts_with('/') {
            if let Some(last) = commands.last_mut() {
                last.args.push(token.to_string());
                i += 1;
                continue;
            }
            return Err(ParseError::MissingOperator);
        }

        if let Some(last) = commands.last() {
            if last.pipe.is_none() {
                return Err(ParseError::MissingOperator);
            }
        }

        // Strip urgency suffix before validation and normalization
        let (bare_token, urgency) = strip_urgency(token).ok_or(ParseError::InvalidBang)?;

        if bare_token.chars().any(|c| c.is_ascii_digit()) {
            if parse_test_id(bare_token).is_none() {
                return Err(ParseError::InvalidDigits);
            }
        }

        let name = normalize_name(bare_token);
        let test_id = parse_test_id(bare_token);
        let mut cmd = Command::new(name);
        cmd.raw = token.to_string();
        cmd.priority = infer_priority(bare_token);
        cmd.urgency = urgency;
        cmd.test_id = test_id;
        commands.push(cmd);
        pipeline_closed = false;
        i += 1;
    }

    if !commands.is_empty() {
        pipelines.push(Pipeline {
            commands,
            operator: None,
        });
    }

    Ok(Program { pipelines })
}

fn is_redirection(token: &str) -> bool {
    token == ">" || token == ">>"
}

fn is_and_or(token: &str) -> bool {
    token == "&&" || token == "||"
}

fn is_operator(token: &str) -> bool {
    matches!(token, "&&" | "||" | "|" | "|&")
}

fn parse_operator(token: &str) -> Option<Op> {
    match token {
        "&&" => Some(Op::And),
        "||" => Some(Op::Or),
        "|" => Some(Op::Pipe),
        "|&" => Some(Op::PipeErr),
        _ => None,
    }
}

pub mod ast;
pub mod errors;
pub mod lexer;
pub mod normalize;
pub mod priority;
pub mod urgency;
