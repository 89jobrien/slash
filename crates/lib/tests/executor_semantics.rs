use slash_lib::executor::{Execute, ExecutionError, PipeValue};
use slash_lib::parser::ast::Program;
use slash_lib::parser::parse;

struct StubExecutor;

impl Execute for StubExecutor {
    fn execute(&self, _program: &Program) -> Result<PipeValue, ExecutionError> {
        Err(ExecutionError::NotImplemented)
    }
}

#[test]
fn optional_pipe_chain_parses() {
    let prog = parse("/foo? | /bar? | /baz").unwrap();
    let pipeline = &prog.pipelines[0];
    assert_eq!(pipeline.commands.len(), 3);
    assert!(pipeline.commands[0].optional);
    assert!(pipeline.commands[1].optional);
    assert!(!pipeline.commands[2].optional);
}

#[test]
fn execute_trait_is_implementable() {
    let prog = parse("/foo? | /bar? | /baz").unwrap();
    let result = StubExecutor.execute(&prog);
    assert!(matches!(result, Err(ExecutionError::NotImplemented)));
}
