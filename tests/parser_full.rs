use slash_command_language::parser::parse;

#[test]
fn parses_pipelines_and_ops() {
    let input = "!! /A | /b && /c || /d";
    let ast = parse(input).expect("parse should succeed");
    assert_eq!(ast.pipelines.len(), 3);
}

#[test]
fn rejects_redirection_mid_pipeline() {
    let input = "/a > out | /b";
    assert!(parse(input).is_err());
}
