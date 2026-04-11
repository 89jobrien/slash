use slash_lang::parser::parse;

#[test]
fn invalid_bang_position() {
    let err = parse("/a ! /b").unwrap_err();
    assert!(format!("{err:?}").contains("InvalidBang"));
}
