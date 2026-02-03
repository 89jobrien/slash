use slash_command_language::parser::parse;

#[test]
fn invalid_bang_position() {
    let err = parse("/a ! /b").unwrap_err();
    assert!(format!("{err:?}").contains("InvalidBang"));
}
