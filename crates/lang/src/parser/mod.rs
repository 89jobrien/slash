//! Parses Slash source into command pipelines and conditional program chains.

use crate::parser::ast::{Command, Op, Pipeline, Program, Redirection};
use crate::parser::chain::parse_builder_chain;
use crate::parser::errors::ParseError;
use crate::parser::lexer::Token;
use crate::parser::normalize::normalize_name;
use crate::parser::normalize::parse_test_id;
use crate::parser::priority::infer_priority;
use crate::parser::span::Span;
use crate::parser::suffixes::{strip_optional, strip_urgency, strip_verbosity};

/// Resource bounds enforced by [`parse`] / [`parse_with_limits`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseLimits {
    /// Maximum source length in bytes.
    pub max_source_bytes: usize,
    /// Maximum number of lexed tokens.
    pub max_tokens: usize,
    /// Maximum number of pipelines in a program.
    pub max_pipelines: usize,
    /// Maximum number of commands in a single pipeline.
    pub max_commands_per_pipeline: usize,
    /// Maximum parentheses nesting depth.
    pub max_paren_depth: usize,
}

impl Default for ParseLimits {
    fn default() -> Self {
        Self {
            max_source_bytes: 65_536,
            max_tokens: 4_096,
            max_pipelines: 256,
            max_commands_per_pipeline: 256,
            max_paren_depth: 64,
        }
    }
}

/// Parse a slash-command string into a [`Program`] AST.
///
/// # Grammar (informally)
///
/// ```text
/// program  := pipeline ( ( '&&' | '||' ) pipeline )*
/// pipeline := command  ( ( '|'  | '|&' ) command  )* redirect?
/// redirect := ( '>' | '>>' ) filename
/// command  := SLASH_TOKEN arg*
/// ```
///
/// Tokenization splits on ASCII whitespace only — no quoting, no escaping.
///
/// # Priority inference
///
/// Priority is inferred from the **raw** command token's casing before normalization:
///
/// | Shape          | Priority |
/// |----------------|----------|
/// | `ALL_CAPS`     | Max      |
/// | `TitleCase`    | High     |
/// | `camelCase`    | Medium   |
/// | `kebab-case`   | Low      |
/// | `snake_case`   | Lowest   |
///
/// # Errors
///
/// Returns [`ParseError`] on any structural violation, including:
/// - Two commands in sequence without an operator
/// - Standalone `!`/`!!`/`!!!` urgency tokens
/// - More than three `!` markers on a command
/// - Double `??` optional suffix
/// - Malformed builder chain (unmatched parentheses)
/// - Redirection followed by a non-`&&`/`||` token
/// - Digits in command names outside the `/test`-family
///
/// # Examples
///
/// ```rust
/// use slash_lang::parser::parse;
/// use slash_lang::parser::ast::{Priority, Urgency};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let program = parse("/Build.target(release)! | /test")?;
/// let cmd = &program.pipelines[0].commands[0];
/// assert_eq!(cmd.name, "build");
/// assert_eq!(cmd.priority, Priority::High);
/// assert_eq!(cmd.urgency, Urgency::Low);
/// assert_eq!(cmd.args[0].name, "target");
/// assert_eq!(cmd.args[0].value_str().as_deref(), Some("release"));
/// # Ok(())
/// # }
/// ```
#[must_use = "parsing produces a Program AST; ignoring it is likely a bug"]
pub fn parse(input: &str) -> Result<Program, ParseError> {
    parse_with_limits(input, &ParseLimits::default())
}

/// Parse with explicit [`ParseLimits`]. See [`parse`] for grammar and errors.
#[must_use = "parsing produces a Program AST; ignoring it is likely a bug"]
pub fn parse_with_limits(input: &str, limits: &ParseLimits) -> Result<Program, ParseError> {
    if input.len() > limits.max_source_bytes {
        return Err(ParseError::LimitExceeded {
            kind: crate::parser::errors::LimitKind::SourceBytes,
            span: Span::new(limits.max_source_bytes, input.len()),
        });
    }
    let tokens = lexer::lex_with_limits(input, limits)?;
    if tokens.len() > limits.max_tokens {
        return Err(ParseError::LimitExceeded {
            kind: crate::parser::errors::LimitKind::Tokens,
            span: tokens[limits.max_tokens].span,
        });
    }
    if tokens.is_empty() {
        return Err(ParseError::EmptyProgram {
            span: Span::new(0, input.len()),
        });
    }
    let mut pipelines: Vec<Pipeline> = Vec::new();
    let mut commands: Vec<Command> = Vec::new();
    let mut after_redirection = false;
    let mut last_operator: Option<(String, Span)> = None;

    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i].token;

        if after_redirection && !matches!(token, Token::And | Token::Or) {
            return Err(ParseError::InvalidRedirection {
                token: token_str(token),
                span: tokens[i].span,
            });
        }

        match token {
            Token::And => {
                push_pipeline(
                    &mut commands,
                    &mut pipelines,
                    Op::And,
                    token,
                    tokens[i].span,
                )?;
                if pipelines.len() > limits.max_pipelines {
                    return Err(ParseError::LimitExceeded {
                        kind: crate::parser::errors::LimitKind::Pipelines,
                        span: tokens[i].span,
                    });
                }
                last_operator = Some((token_str(token), tokens[i].span));
                after_redirection = false;
                i += 1;
            }

            Token::Or => {
                push_pipeline(&mut commands, &mut pipelines, Op::Or, token, tokens[i].span)?;
                if pipelines.len() > limits.max_pipelines {
                    return Err(ParseError::LimitExceeded {
                        kind: crate::parser::errors::LimitKind::Pipelines,
                        span: tokens[i].span,
                    });
                }
                last_operator = Some((token_str(token), tokens[i].span));
                after_redirection = false;
                i += 1;
            }

            Token::Pipe | Token::PipeErr => {
                if commands.is_empty() {
                    return Err(ParseError::MissingOperator {
                        token: token_str(token),
                        span: tokens[i].span,
                    });
                }
                let op = if matches!(token, Token::PipeErr) {
                    Op::PipeErr
                } else {
                    Op::Pipe
                };
                if let Some(last) = commands.last_mut() {
                    if last.pipe.is_some() {
                        return Err(ParseError::MissingOperator {
                            token: token_str(token),
                            span: tokens[i].span,
                        });
                    }
                    last.pipe = Some(op);
                }
                last_operator = Some((token_str(token), tokens[i].span));
                i += 1;
            }

            Token::Redirect | Token::Append => {
                if commands.is_empty() {
                    return Err(ParseError::InvalidRedirection {
                        token: token_str(token),
                        span: tokens[i].span,
                    });
                }
                if i + 1 >= tokens.len() {
                    return Err(ParseError::InvalidRedirection {
                        token: token_str(token),
                        span: tokens[i].span,
                    });
                }
                let target_token = &tokens[i + 1].token;
                if matches!(
                    target_token,
                    Token::And
                        | Token::Or
                        | Token::Pipe
                        | Token::PipeErr
                        | Token::Redirect
                        | Token::Append
                ) {
                    return Err(ParseError::InvalidRedirection {
                        token: token_str(token),
                        span: tokens[i].span,
                    });
                }
                let target = match target_token {
                    Token::Word(w) => w.clone(),
                    Token::Command(c) => c.clone(),
                    Token::VarRef(k) => format_varref_braced(k),
                    Token::Interpolated(segs) => segs
                        .iter()
                        .map(|s| match s {
                            segment::Segment::Literal(l) => l.clone(),
                            segment::Segment::VarRef(k) => format_varref_braced(k),
                        })
                        .collect(),
                    _ => {
                        return Err(ParseError::InvalidRedirection {
                            token: token_str(token),
                            span: tokens[i].span,
                        })
                    }
                };
                let redirect = if matches!(token, Token::Redirect) {
                    Redirection::Truncate(target)
                } else {
                    Redirection::Append(target)
                };
                if let Some(last) = commands.last_mut() {
                    last.redirect = Some(redirect);
                }
                after_redirection = true;
                i += 2;
            }

            Token::Word(w) => {
                return Err(if w.starts_with('!') {
                    ParseError::InvalidBang {
                        token: w.clone(),
                        span: tokens[i].span,
                    }
                } else {
                    ParseError::MissingOperator {
                        token: w.clone(),
                        span: tokens[i].span,
                    }
                });
            }

            Token::VarRef(_) | Token::Interpolated(_) => {
                return Err(ParseError::MissingOperator {
                    token: token_str(token),
                    span: tokens[i].span,
                });
            }

            Token::Command(raw) => {
                if let Some(last) = commands.last() {
                    if last.pipe.is_none() {
                        return Err(ParseError::MissingOperator {
                            token: raw.clone(),
                            span: tokens[i].span,
                        });
                    }
                }

                // Strip suffixes outer → inner: urgency(!), verbosity(+/-), optional(?)
                let (after_urgency, urgency) =
                    strip_urgency(raw).ok_or_else(|| ParseError::InvalidBang {
                        token: raw.clone(),
                        span: tokens[i].span,
                    })?;
                let (after_verbosity, verbosity) = strip_verbosity(after_urgency);
                let (bare_token, optional) =
                    strip_optional(after_verbosity).map_err(|_| ParseError::InvalidSuffix {
                        token: raw.clone(),
                        span: tokens[i].span,
                    })?;

                // Split command name, primary arg, and builder chain.
                // Chain errors carry spans relative to `bare_token`, which is a
                // prefix of `raw`, so offsetting by the token start yields
                // source coordinates. MalformedChain token becomes the raw token.
                let parts = parse_builder_chain(bare_token).map_err(|e| {
                    let base = tokens[i].span.start;
                    match e {
                        ParseError::MalformedChain { span, .. } => ParseError::MalformedChain {
                            token: raw.clone(),
                            span: Span::new(span.start + base, span.end + base),
                        },
                        ParseError::UnclosedVariable { token, span } => {
                            ParseError::UnclosedVariable {
                                token,
                                span: Span::new(span.start + base, span.end + base),
                            }
                        }
                        other => other,
                    }
                })?;
                let (cmd_raw, args) = (parts.name, parts.args);

                if cmd_raw.chars().any(|c| c.is_ascii_digit()) && parse_test_id(&cmd_raw).is_none()
                {
                    return Err(ParseError::InvalidDigits {
                        token: raw.clone(),
                        span: tokens[i].span,
                    });
                }

                let name = normalize_name(&cmd_raw);
                if name.is_empty() {
                    return Err(ParseError::EmptyCommandName {
                        token: raw.clone(),
                        span: tokens[i].span,
                    });
                }
                let test_id = parse_test_id(&cmd_raw);
                let mut cmd = Command::new(name, infer_priority(&cmd_raw));
                cmd.raw = raw.to_string();
                cmd.span = tokens[i].span;
                cmd.urgency = urgency;
                cmd.verbosity = verbosity;
                cmd.optional = optional;
                cmd.primary = parts.primary;
                cmd.args = args;
                cmd.test_id = test_id;
                commands.push(cmd);
                if commands.len() > limits.max_commands_per_pipeline {
                    return Err(ParseError::LimitExceeded {
                        kind: crate::parser::errors::LimitKind::CommandsPerPipeline,
                        span: tokens[i].span,
                    });
                }
                last_operator = None;
                after_redirection = false;
                i += 1;
            }
        }
    }

    if let Some((token, span)) = last_operator {
        return Err(ParseError::TrailingOperator { token, span });
    }

    if !commands.is_empty() {
        if pipelines.len() + 1 > limits.max_pipelines {
            return Err(ParseError::LimitExceeded {
                kind: crate::parser::errors::LimitKind::Pipelines,
                span: tokens[tokens.len() - 1].span,
            });
        }
        pipelines.push(Pipeline {
            commands,
            operator: None,
        });
    }

    Ok(Program { pipelines })
}

pub mod ast;
pub mod chain;
pub mod errors;
pub mod lexer;
pub mod normalize;
pub mod priority;
pub mod segment;
pub mod span;
pub mod suffixes;

fn push_pipeline(
    commands: &mut Vec<Command>,
    pipelines: &mut Vec<Pipeline>,
    op: Op,
    token: &Token,
    span: Span,
) -> Result<(), ParseError> {
    if commands.is_empty() {
        return Err(ParseError::MissingOperator {
            token: token_str(token),
            span,
        });
    }
    pipelines.push(Pipeline {
        commands: std::mem::take(commands),
        operator: Some(op),
    });
    Ok(())
}

fn format_varref(key: &str) -> String {
    format!("${key}")
}

/// Braced reconstruction for redirect targets: preserves the variable
/// boundary when the target is re-segmented at resolution time
/// (`${DIR}suffix` must not collapse into `$DIRsuffix`).
fn format_varref_braced(key: &str) -> String {
    format!("${{{key}}}")
}

fn token_str(token: &Token) -> String {
    match token {
        Token::Command(s) | Token::Word(s) => s.clone(),
        Token::VarRef(k) => format_varref(k),
        Token::Interpolated(segs) => segs
            .iter()
            .map(|s| match s {
                segment::Segment::Literal(l) => l.clone(),
                segment::Segment::VarRef(k) => format_varref(k),
            })
            .collect(),
        Token::Pipe => "|".to_string(),
        Token::PipeErr => "|&".to_string(),
        Token::And => "&&".to_string(),
        Token::Or => "||".to_string(),
        Token::Redirect => ">".to_string(),
        Token::Append => ">>".to_string(),
    }
}
