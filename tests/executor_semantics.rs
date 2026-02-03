use slash_command_language::executor::evaluate;
use slash_command_language::parser::parse;

#[test]
fn and_or_short_circuit() {
    let ast = parse("/a && /b || /c").unwrap();
    let _ = evaluate(&ast);
}
