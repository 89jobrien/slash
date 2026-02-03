use slash_command_language::parser::ast::{Command, Op, Pipeline, Program};

#[test]
fn ast_structs_exist() {
    let _ = Program { pipelines: vec![] };
    let _ = Pipeline {
        commands: vec![],
        operator: None,
    };
    let _ = Command::new("build".into());
    let _ = Op::And;
}
