use crux::prelude::Agent;
use slash_core::crux_agent::{slash_plan, SlashPlanAgent};

/// Verify the agent produces two named trace steps.
#[tokio::test]
async fn slash_plan_records_two_trace_steps() {
    let result = slash_plan("/echo && /write".into()).await;
    assert!(result.value().is_ok(), "agent failed: {:?}", result.value());

    let steps = &result.steps;
    let names: Vec<&str> = steps.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"parse_input"), "missing parse_input step");
    assert!(names.contains(&"compile_plan"), "missing compile_plan step");
}

/// Verify parse summary counts match the structure of the input.
#[tokio::test]
async fn slash_plan_parse_summary_is_accurate() {
    // Two pipelines joined by &&, each with one command.
    let result = slash_plan("/echo && /write".into()).await;
    let plan_result = result.value().unwrap();

    assert_eq!(plan_result.parse.pipeline_count, 2);
    assert_eq!(plan_result.parse.command_count, 2);
}

/// Verify plan summary reflects the compiled step sequence.
#[tokio::test]
async fn slash_plan_plan_summary_is_accurate() {
    let result = slash_plan("/echo && /write".into()).await;
    let plan_result = result.value().unwrap();

    // && produces two sequential steps.
    assert_eq!(plan_result.plan.step_count, 2);
    assert!(!plan_result.plan.has_optional);
    assert!(!plan_result.plan.has_error_recovery);
    assert_eq!(
        plan_result.plan.step_kinds,
        vec!["sequential", "sequential"]
    );
}

/// Verify that a parse error propagates cleanly through the trace.
#[tokio::test]
async fn slash_plan_parse_failure_is_traced() {
    // Two consecutive slash commands without an operator is a parse error.
    let result = slash_plan("/echo /write".into()).await;
    assert!(result.value().is_err(), "expected parse error, got Ok");
}

/// Verify pipe steps are reflected in the plan summary.
#[tokio::test]
async fn slash_plan_pipe_produces_pipe_step_kinds() {
    let result = slash_plan("/read | /write".into()).await;
    let plan_result = result.value().unwrap();

    assert!(
        plan_result.plan.step_kinds.iter().any(|k| k == "pipe"),
        "expected at least one pipe step, got {:?}",
        plan_result.plan.step_kinds
    );
}

/// Confirm agent name matches the function name.
#[test]
fn slash_plan_agent_name() {
    assert_eq!(SlashPlanAgent::name(), "slash_plan");
}
