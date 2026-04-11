use slash_lang::parser::lexer::lex;

#[test]
fn splits_on_whitespace_only() {
    let tokens = lex("/a  /b\n/c\targ").unwrap();
    assert_eq!(tokens, vec!["/a", "/b", "/c", "arg"]);
}
