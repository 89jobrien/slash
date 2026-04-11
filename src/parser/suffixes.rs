use crate::parser::ast::Urgency;

/// Strips trailing `!` markers (urgency). Returns `Some((bare, urgency))` for 0–3, `None` for 4+.
pub fn strip_urgency(token: &str) -> Option<(&str, Urgency)> {
    let bare = token.trim_end_matches('!');
    let count = token.len() - bare.len();
    let urgency = match count {
        0 => Urgency::None,
        1 => Urgency::Low,
        2 => Urgency::Medium,
        3 => Urgency::High,
        _ => return None,
    };
    Some((bare, urgency))
}

/// Strips trailing `+` or `-` markers (verbosity). Returns `(bare, verbosity)`.
/// Positive = more verbose, negative = quieter. Each additional `+`/`-` adds one level.
pub fn strip_verbosity(token: &str) -> (&str, i8) {
    if token.ends_with('+') {
        let bare = token.trim_end_matches('+');
        let count = (token.len() - bare.len()) as i8;
        (bare, count)
    } else if token.ends_with('-') {
        let bare = token.trim_end_matches('-');
        let count = (token.len() - bare.len()) as i8;
        (bare, -count)
    } else {
        (token, 0)
    }
}

/// Strips a single trailing `?` (optional return). Returns `(bare, optional)`.
pub fn strip_optional(token: &str) -> (&str, bool) {
    match token.strip_suffix('?') {
        Some(bare) if !bare.ends_with('?') => (bare, true),
        _ => (token, false),
    }
}
