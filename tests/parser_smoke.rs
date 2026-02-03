use slash_command_language::parser::parse;

#[test]
fn parses_single_command() {
    let input = "/build --flag=value";
    let ast = parse(input).expect("parse should succeed");
    assert_eq!(ast.pipelines.len(), 1);
}
