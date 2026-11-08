//! Splits interpolated values into literal text and variable-reference segments.

use crate::parser::errors::ParseError;

/// A fragment of an interpolated string.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Segment {
    /// Literal text (no variable reference).
    Literal(String),
    /// A variable reference: `$KEY` or `${KEY}`.
    VarRef(String),
    /// A previous-output reference: `$^`.
    PrevOutput,
}

/// Parse a raw string into segments, recognizing `$KEY` and `${KEY}` patterns.
///
/// Returns `ParseError` if `${` appears without a closing `}`.
/// Overhead bytes for a braced variable reference: `${` prefix + `}` suffix.
const BRACE_OVERHEAD: usize = 3;

/// Splits input into literal and `$KEY`/`${KEY}` segments.
///
/// # Errors
///
/// Returns [`ParseError::UnclosedVariable`] when `${` has no closing `}`.
///
/// # Examples
///
/// ```rust
/// use slash_lang::parser::segment::{segment, Segment};
///
/// let parts = segment("hello $USER")?;
/// assert_eq!(
///     parts,
///     vec![
///         Segment::Literal("hello ".into()),
///         Segment::VarRef("USER".into()),
///     ]
/// );
/// # Ok::<(), slash_lang::parser::errors::ParseError>(())
/// ```
pub fn segment(input: &str) -> Result<Vec<Segment>, ParseError> {
    let mut segments: Vec<Segment> = Vec::new();
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut literal_start = 0;

    while i < len {
        if bytes[i] == b'$' && i + 1 < len {
            if bytes[i + 1] == b'{' {
                let close =
                    input[i + 2..]
                        .find('}')
                        .ok_or_else(|| ParseError::UnclosedVariable {
                            token: input.to_string(),
                            position: i,
                        })?;
                if i > literal_start {
                    segments.push(Segment::Literal(input[literal_start..i].to_string()));
                }
                let key = &input[i + 2..i + 2 + close];
                segments.push(Segment::VarRef(key.to_string()));
                i = i + BRACE_OVERHEAD + close;
                literal_start = i;
                continue;
            } else if bytes[i + 1] == b'^' {
                if i > literal_start {
                    segments.push(Segment::Literal(input[literal_start..i].to_string()));
                }
                segments.push(Segment::PrevOutput);
                i += 2;
                literal_start = i;
                continue;
            } else if bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_' {
                let start = i + 1;
                let mut end = start;
                while end < len && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                    end += 1;
                }
                if i > literal_start {
                    segments.push(Segment::Literal(input[literal_start..i].to_string()));
                }
                let key = &input[start..end];
                segments.push(Segment::VarRef(key.to_string()));
                i = end;
                literal_start = i;
                continue;
            }
        }
        i += 1;
    }

    if literal_start < len {
        segments.push(Segment::Literal(input[literal_start..].to_string()));
    }

    if segments.is_empty() {
        segments.push(Segment::Literal(String::new()));
    }

    Ok(segments)
}
