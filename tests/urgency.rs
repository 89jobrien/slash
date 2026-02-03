use slash_command_language::parser::ast::Urgency;
use slash_command_language::parser::urgency::parse_urgency;

#[test]
fn urgency_from_bang_count() {
    assert_eq!(parse_urgency("!"), Some(Urgency::Low));
    assert_eq!(parse_urgency("!!"), Some(Urgency::Medium));
    assert_eq!(parse_urgency("!!!"), Some(Urgency::High));
    assert_eq!(parse_urgency("!!!!"), None);
}
