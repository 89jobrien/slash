use crate::parser::ast::Urgency;

pub fn parse_urgency(token: &str) -> Option<Urgency> {
    match token {
        "!" => Some(Urgency::Low),
        "!!" => Some(Urgency::Medium),
        "!!!" => Some(Urgency::High),
        _ => None,
    }
}
