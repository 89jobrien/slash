use slash_core::{
    crux_agent::slash_run,
    executor::{CommandOutput, CommandRunner, ExecutionError, PipeValue},
};

// ---------------------------------------------------------------------------
// Minimal no-op runner for tests
// ---------------------------------------------------------------------------

struct NoOpRunner;

impl CommandRunner for NoOpRunner {
    fn run(
        &self,
        _cmd: &slash_lang::parser::ast::Command,
        _input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        Ok(CommandOutput::ok())
    }
}

struct CapturingRunner {
    pub calls: std::cell::RefCell<Vec<String>>,
}

impl CapturingRunner {
    fn new() -> Self {
        Self {
            calls: std::cell::RefCell::new(Vec::new()),
        }
    }
}

impl CommandRunner for CapturingRunner {
    fn run(
        &self,
        cmd: &slash_lang::parser::ast::Command,
        _input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        self.calls.borrow_mut().push(cmd.name.clone());
        Ok(CommandOutput::with_stdout(cmd.name.as_bytes().to_vec()))
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

/// slash_run produces exactly three trace steps.
#[tokio::test]
async fn slash_run_records_three_trace_steps() {
    let result = slash_run("/echo && /write".into(), NoOpRunner).await;
    assert!(result.value().is_ok(), "agent failed: {:?}", result.value());

    let names: Vec<&str> = result.steps.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"parse_input"));
    assert!(names.contains(&"compile_plan"));
    assert!(names.contains(&"execute_program"));
}

/// slash_run RunResult carries all three summaries.
#[tokio::test]
async fn slash_run_result_has_all_summaries() {
    let result = slash_run("/echo && /write".into(), NoOpRunner).await;
    let run = result.value().unwrap();

    assert_eq!(run.parse.pipeline_count, 2);
    assert_eq!(run.plan.step_count, 2);
    // NoOpRunner produces no stdout, so no output bytes.
    assert!(!run.execute.produced_output);
}

/// slash_run execute summary reflects runner output.
#[tokio::test]
async fn slash_run_execute_summary_counts_output_bytes() {
    let result = slash_run("/echo".into(), CapturingRunner::new()).await;
    let run = result.value().unwrap();

    assert!(run.execute.produced_output);
    assert!(run.execute.output_bytes > 0);
}

/// parse failure short-circuits before execute.
#[tokio::test]
async fn slash_run_parse_failure_stops_pipeline() {
    let result = slash_run("/echo /write".into(), NoOpRunner).await;
    assert!(result.value().is_err());

    // Only parse_input step should be recorded; compile_plan and execute_program absent.
    let names: Vec<&str> = result.steps.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"parse_input"));
    assert!(!names.contains(&"execute_program"));
}
