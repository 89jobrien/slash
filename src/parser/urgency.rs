use crate::parser::ast::Urgency;

/// Strips trailing `!` markers from a command token.
/// Returns `Some((bare_token, urgency))` for 0–3 bangs, `None` for 4+.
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
