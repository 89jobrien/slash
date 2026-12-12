//! Parses primary arguments and dotted builder chains from command tokens.

use crate::parser::ast::Arg;
use crate::parser::errors::ParseError;
use crate::parser::segment::{segment, Segment};
use crate::parser::span::Span;

/// Result of parsing a builder chain: command name, optional primary arg, and method args.
#[derive(Debug, Clone, Default)]
pub(crate) struct ChainParts {
    pub name: String,
    pub primary: Option<Vec<Segment>>,
    pub args: Vec<Arg>,
}

fn malformed(bare: &str) -> ParseError {
    ParseError::MalformedChain {
        token: bare.to_string(),
        span: Span::new(0, bare.len()),
    }
}

fn offset_span(span: Span, by: usize) -> Span {
    Span::new(span.start + by, span.end + by)
}

/// Splits a bare command token (urgency/optional already stripped) into the command
/// name, optional primary argument, and builder-chain arguments.
///
/// `/read(src/main.rs)` → name=`read`, primary=`Some("src/main.rs")`, args=`[]`
/// `/edit(path).find(old).replace(new)` → name=`edit`, primary=`Some("path")`, args=`[find(old), replace(new)]`
/// `/echo.text(hello)` → name=`echo`, primary=`None`, args=`[text(hello)]`
/// `/build` → name=`build`, primary=`None`, args=`[]`
///
/// Errors carry spans relative to `bare`; the caller offsets them into source
/// coordinates.
pub(crate) fn parse_builder_chain(bare: &str) -> Result<ChainParts, ParseError> {
    let s = bare.trim_start_matches('/');
    let s_offset = bare.len() - s.len();

    // Check for primary arg: `/cmd(value)` or `/cmd(value).method(...)`.
    // Find `(` before any `.` at depth 0 to detect primary arg.
    let first_open = s.find('(');
    let first_dot = find_dot_at_depth_zero(s);

    if let Some(paren_pos) = first_open {
        if first_dot.is_none_or(|dot| paren_pos < dot) {
            // Primary arg present: `/cmd(value)...`
            let cmd_name = &s[..paren_pos];
            let rest = &s[paren_pos..];

            // Extract the balanced primary arg value.
            let (primary_val, remainder) =
                extract_balanced_parens(rest).map_err(|()| malformed(bare))?;

            let value_start = s_offset + paren_pos + 1;
            let primary = if primary_val.is_empty() {
                None
            } else {
                Some(segment(primary_val).map_err(|e| offset_error(e, value_start))?)
            };

            let args = if let Some(after_dot) = remainder.strip_prefix('.') {
                // after_dot starts in `s` at paren_pos + 1 + len + 1 (close) + 1 (dot)
                let chain_start = s_offset + paren_pos + 1 + primary_val.len() + 2;
                parse_chain(after_dot, chain_start, bare)?
            } else if remainder.is_empty() {
                vec![]
            } else {
                return Err(malformed(bare));
            };

            return Ok(ChainParts {
                name: cmd_name.to_string(),
                primary,
                args,
            });
        }
    }

    // No primary arg — original logic.
    match s.split_once('.') {
        Some((cmd_raw, chain)) => {
            let chain_start = s_offset + cmd_raw.len() + 1;
            Ok(ChainParts {
                name: cmd_raw.to_string(),
                args: parse_chain(chain, chain_start, bare)?,
                primary: None,
            })
        }
        None => Ok(ChainParts {
            name: s.to_string(),
            primary: None,
            args: Vec::new(),
        }),
    }
}

fn offset_error(err: ParseError, by: usize) -> ParseError {
    match err {
        ParseError::UnclosedVariable { token, span } => ParseError::UnclosedVariable {
            token,
            span: offset_span(span, by),
        },
        other => other,
    }
}

/// Find the position of the first `.` that is not inside parentheses.
fn find_dot_at_depth_zero(s: &str) -> Option<usize> {
    let mut depth: usize = 0;
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
            }
            '.' if depth == 0 => return Some(i),
            _ => {}
        }
    }
    None
}

/// Given a string starting with `(`, extract the balanced content and return
/// (inner_value, remainder_after_close_paren).
fn extract_balanced_parens(s: &str) -> Result<(&str, &str), ()> {
    debug_assert!(s.starts_with('('));
    let mut depth: usize = 0;
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    let inner = &s[1..i];
                    let remainder = &s[i + 1..];
                    return Ok((inner, remainder));
                }
            }
            _ => {}
        }
    }
    Err(())
}

fn parse_chain(chain: &str, chain_start: usize, bare: &str) -> Result<Vec<Arg>, ParseError> {
    split_segments(chain, bare)?
        .into_iter()
        .filter(|(_, s)| !s.is_empty())
        .map(|(start, seg)| parse_arg(seg, chain_start + start, bare))
        .collect()
}

/// Splits a chain string on `.` only when not inside parentheses.
/// Handles values containing dots: `flag(1.0)` is one segment.
/// Returns each segment with its start byte offset within `chain`.
fn split_segments<'a>(chain: &'a str, bare: &str) -> Result<Vec<(usize, &'a str)>, ParseError> {
    let mut segments = Vec::new();
    let mut depth: usize = 0;
    let mut start = 0;
    for (i, ch) in chain.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                if depth == 0 {
                    return Err(malformed(bare));
                }
                depth -= 1;
            }
            '.' if depth == 0 => {
                segments.push((start, &chain[start..i]));
                start = i + 1;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(malformed(bare));
    }
    segments.push((start, &chain[start..]));
    Ok(segments)
}

/// Parses a single chain segment.
/// `flag(val)` → `Arg { name: "flag", value: Some("val") }`
/// `flag()`   → `Arg { name: "flag", value: None }`
/// `flag`     → `Arg { name: "flag", value: None }`
/// Returns `Err` if the segment contains `(` without a matching `)`.
/// `seg_start` is the segment's start offset within `bare`.
fn parse_arg(seg: &str, seg_start: usize, bare: &str) -> Result<Arg, ParseError> {
    if let Some((name, rest)) = seg.split_once('(') {
        let value_str = rest.strip_suffix(')').ok_or_else(|| malformed(bare))?;
        let value_start = seg_start + name.len() + 1;
        let value = if value_str.is_empty() {
            None
        } else {
            Some(segment(value_str).map_err(|e| offset_error(e, value_start))?)
        };
        Ok(Arg {
            name: name.to_string(),
            value,
        })
    } else {
        Ok(Arg {
            name: seg.to_string(),
            value: None,
        })
    }
}
