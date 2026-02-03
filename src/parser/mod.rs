use crate::parser::ast::{Command, Op, Pipeline, Program, Redirection, Urgency};
use crate::parser::errors::ParseError;
use crate::parser::lexer::lex;
use crate::parser::normalize::{normalize_name, parse_test_id};
use crate::parser::priority::infer_priority;
use crate::parser::urgency::parse_urgency;

pub fn parse(input: &str) -> Result<Program, ParseError> {
    let tokens = lex(input)?;
    let mut pipelines: Vec<Pipeline> = Vec::new();
    let mut commands: Vec<Command> = Vec::new();
    let mut pending_urgency: Option<Urgency> = None;
    let mut pipeline_closed = false;

    let mut i = 0;
    while i < tokens.len() {
        let token = tokens[i].as_str();

        if pipeline_closed && !is_and_or(token) {
            return Err(ParseError::InvalidRedirection);
        }

        if let Some(urgency) = parse_urgency(token) {
            if !commands.is_empty() || pending_urgency.is_some() {
                return Err(ParseError::InvalidBang);
            }
            pending_urgency = Some(urgency);
            i += 1;
            continue;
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
                    pending_urgency = None;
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
                if pending_urgency.is_some() {
                    return Err(ParseError::InvalidBang);
                }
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

        if token.chars().any(|c| c.is_ascii_digit()) {
            let test_id = parse_test_id(token);
            if test_id.is_none() {
                return Err(ParseError::InvalidDigits);
            }
        }

        let name = normalize_name(token);
        let test_id = parse_test_id(token);
        let mut cmd = Command::new(name);
        cmd.raw = token.to_string();
        cmd.priority = infer_priority(token);
        cmd.urgency = pending_urgency.take().unwrap_or(Urgency::None);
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
