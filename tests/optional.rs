use slash::parser::parse;
use slash::parser::ast::Urgency;
use slash::parser::suffixes::strip_optional;

#[test]
fn strip_optional_suffix() {
    assert_eq!(strip_optional("/foo?"), ("/foo", true));
    assert_eq!(strip_optional("/foo"), ("/foo", false));
    assert_eq!(strip_optional("/foo??"), ("/foo??", false)); // double ? is not optional
}

#[test]
fn parses_optional_command() {
    let prog = parse("/foo?").unwrap();
    let cmd = &prog.pipelines[0].commands[0];
    assert!(cmd.optional);
    assert_eq!(cmd.name, "foo");
}

#[test]
fn parses_optional_with_urgency() {
    let prog = parse("/foo?!!").unwrap();
    let cmd = &prog.pipelines[0].commands[0];
    assert!(cmd.optional);
    assert_eq!(cmd.urgency, Urgency::Medium);
    assert_eq!(cmd.name, "foo");
}

#[test]
fn non_optional_command_has_optional_false() {
    let prog = parse("/foo!!").unwrap();
    let cmd = &prog.pipelines[0].commands[0];
    assert!(!cmd.optional);
}
