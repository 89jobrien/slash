use crate::parser::ast::{Command, Op, Pipeline, Program, Redirection};
use crate::parser::chain::parse_builder_chain;
use crate::parser::errors::ParseError;
use crate::parser::lexer::lex;
use crate::parser::normalize::parse_test_id;
use crate::parser::normalize::normalize_name;
use crate::parser::priority::infer_priority;
use crate::parser::suffixes::{strip_optional, strip_urgency, strip_verbosity};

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
            return Err(if token.starts_with('!') {
                ParseError::InvalidBang
            } else {
                ParseError::MissingOperator
            });
        }

        if let Some(last) = commands.last() {
            if last.pipe.is_none() {
                return Err(ParseError::MissingOperator);
            }
        }

        // Strip suffixes outer → inner: urgency(!), verbosity(+/-), optional(?)
        let (after_urgency, urgency) = strip_urgency(token).ok_or(ParseError::InvalidBang)?;
        let (after_verbosity, verbosity) = strip_verbosity(after_urgency);
        let (bare_token, optional) = strip_optional(after_verbosity);

        // Split command name from builder chain: `/build.flag(val)` → ("build", [Arg{...}])
        let (cmd_raw, args) = parse_builder_chain(bare_token);

        if cmd_raw.chars().any(|c| c.is_ascii_digit()) {
            if parse_test_id(&cmd_raw).is_none() {
                return Err(ParseError::InvalidDigits);
            }
        }

        let name = normalize_name(&cmd_raw);
        let test_id = parse_test_id(&cmd_raw);
        let mut cmd = Command::new(name);
        cmd.raw = token.to_string();
        cmd.priority = infer_priority(&cmd_raw);
        cmd.urgency = urgency;
        cmd.verbosity = verbosity;
        cmd.optional = optional;
        cmd.args = args;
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
pub mod chain;
pub mod errors;
pub mod lexer;
pub mod normalize;
pub mod priority;
pub mod suffixes;
