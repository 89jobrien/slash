use crate::parser::ast::Arg;

/// Splits a bare command token (urgency/optional already stripped) into the raw command
/// name and its builder-chain arguments.
///
/// `/build.flag1(val1).flag2(val2)` → `("build", [Arg{flag1, Some(val1)}, Arg{flag2, Some(val2)}])`
/// `/build` → `("build", [])`
pub fn parse_builder_chain(bare: &str) -> (String, Vec<Arg>) {
    let s = bare.trim_start_matches('/');
    match s.split_once('.') {
        Some((cmd_raw, chain)) => (cmd_raw.to_string(), parse_chain(chain)),
        None => (s.to_string(), vec![]),
    }
}

fn parse_chain(chain: &str) -> Vec<Arg> {
    split_segments(chain)
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(parse_arg)
        .collect()
}

/// Splits a chain string on `.` only when not inside parentheses.
/// Handles values containing dots: `flag(1.0)` is one segment.
fn split_segments(chain: &str) -> Vec<&str> {
    let mut segments = Vec::new();
    let mut depth: usize = 0;
    let mut start = 0;
    for (i, ch) in chain.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            '.' if depth == 0 => {
                segments.push(&chain[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    segments.push(&chain[start..]);
    segments
}

/// Parses a single chain segment.
/// `flag(val)` → `Arg { name: "flag", value: Some("val") }`
/// `flag()`   → `Arg { name: "flag", value: None }`
/// `flag`     → `Arg { name: "flag", value: None }`
fn parse_arg(segment: &str) -> Arg {
    if let Some((name, rest)) = segment.split_once('(') {
        let value = rest.trim_end_matches(')');
        Arg {
            name: name.to_string(),
            value: if value.is_empty() { None } else { Some(value.to_string()) },
        }
    } else {
        Arg {
            name: segment.to_string(),
            value: None,
        }
    }
}
