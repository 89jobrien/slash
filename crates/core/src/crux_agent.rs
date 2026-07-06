//! Crux-traced orchestration wrapper for Slash.
//!
//! Two entry points:
//! - `slash_plan` (`#[crux::agent]`) — parse + compile_plan; fully replayable
//!   because input/output are `Serialize + DeserializeOwned`.
//! - `slash_run` (manual `CruxCtx`) — parse + compile_plan + execute; generic
//!   over `R: CommandRunner` which cannot cross the serde boundary, so it uses
//!   `CruxCtx` directly rather than the agent macro.

use crux::context::Context as _;
use crux::prelude::{CruxCtx, CruxErr};
use crux::types::crux_value::Crux;
use serde::{Deserialize, Serialize};

use crate::{
    executor::{CommandRunner, Execute, ExecutionError, Executor, PipeValue},
    plan::{program_to_plan, ExecutionPlan, ExecutionStep},
};
use slash_lang::parser::{self, ast::Program, errors::ParseError};

// ============================================================================
// OUTPUT TYPES
// ============================================================================

/// Summary of the parse step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseSummary {
    pub pipeline_count: usize,
    pub command_count: usize,
}

/// Summary of the plan compilation step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanSummary {
    pub step_count: usize,
    pub has_optional: bool,
    pub has_error_recovery: bool,
    pub step_kinds: Vec<String>,
}

/// Result returned by `slash_plan`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanResult {
    pub parse: ParseSummary,
    pub plan: PlanSummary,
}

/// Execution outcome: whether output was produced and how many bytes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecuteSummary {
    pub produced_output: bool,
    pub output_bytes: usize,
}

/// Full result returned by `slash_run`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    pub parse: ParseSummary,
    pub plan: PlanSummary,
    pub execute: ExecuteSummary,
}

// ============================================================================
// HELPERS
// ============================================================================

fn summarize_parse(program: &Program) -> ParseSummary {
    ParseSummary {
        pipeline_count: program.pipelines.len(),
        command_count: program.pipelines.iter().map(|p| p.commands.len()).sum(),
    }
}

fn summarize_plan(plan: &ExecutionPlan) -> PlanSummary {
    let step_kinds = plan
        .steps
        .iter()
        .map(|s| match s {
            ExecutionStep::Sequential { .. } => "sequential",
            ExecutionStep::ErrorRecovery { .. } => "error_recovery",
            ExecutionStep::Pipe { .. } => "pipe",
            ExecutionStep::PipeErr { .. } => "pipe_err",
            ExecutionStep::ContextAccumulation { .. } => "context_accumulation",
        })
        .map(str::to_string)
        .collect();
    PlanSummary {
        step_count: plan.steps.len(),
        has_optional: plan.has_optional,
        has_error_recovery: plan.has_error_recovery,
        step_kinds,
    }
}

fn map_parse_err(e: ParseError) -> CruxErr {
    CruxErr::step_failed("parse_input", format!("{e:?}"))
}

fn map_exec_err(e: ExecutionError) -> CruxErr {
    let msg = match e {
        ExecutionError::Runner(m) => format!("runner: {m}"),
        ExecutionError::Redirect(m) => format!("redirect: {m}"),
    };
    CruxErr::step_failed("execute_program", msg)
}

// ============================================================================
// AGENT
// ============================================================================

/// Parse a slash source string and compile it to an execution plan, recording
/// each stage as a named Crux trace step.
///
/// Input is the raw slash source string; output is a `Crux<PlanResult>`
/// containing typed parse and plan summaries plus the full step trace.
///
/// Execution is a separate concern (Task 2) — the runner is not part of this
/// agent because `CommandRunner` cannot cross the `Serialize + DeserializeOwned`
/// boundary required for Crux replay.
///
/// # Example
///
/// ```rust,ignore
/// use slash_core::crux_agent::slash_plan;
///
/// let crux = slash_plan("/echo hello && /write out.txt".into()).await;
/// assert!(crux.value().is_ok());
/// println!("{:#?}", crux.value().unwrap());
/// ```
#[crux::agent]
pub async fn slash_plan(source: String) -> Crux<PlanResult> {
    // Step 1: parse source into a typed Program AST.
    let program: Program = x
        .step("parse_input", || {
            let src = source.clone();
            async move { parser::parse(&src).map_err(map_parse_err) }
        })
        .await?;

    let parse_summary = summarize_parse(&program);

    // Step 2: compile the Program into a flat ExecutionPlan.
    let plan: ExecutionPlan = x
        .step("compile_plan", || {
            let prog = program.clone();
            async move { Ok(program_to_plan(&prog)) }
        })
        .await?;

    let plan_summary = summarize_plan(&plan);

    Ok(PlanResult {
        parse: parse_summary,
        plan: plan_summary,
    })
}

// ============================================================================
// ORCHESTRATOR (manual CruxCtx — runner is not serializable)
// ============================================================================

/// Run a slash source string through parse → compile_plan → execute, recording
/// each stage as a named Crux trace step.
///
/// Unlike `slash_plan`, this function uses `CruxCtx` directly rather than the
/// `#[crux::agent]` macro because `R: CommandRunner` is a non-serializable
/// capability that cannot cross the `Agent::Input` serde boundary.
///
/// Returns `Crux<RunResult>` containing all three summaries and the full trace.
pub async fn slash_run<R>(source: String, runner: R) -> Crux<RunResult>
where
    R: CommandRunner + Send + 'static,
{
    let mut ctx = CruxCtx::new("slash_run");

    let result: Result<RunResult, CruxErr> = async {
        // Step 1: parse
        let program: Program = ctx
            .step("parse_input", || {
                let src = source.clone();
                async move { parser::parse(&src).map_err(map_parse_err) }
            })
            .await?;

        let parse_summary = summarize_parse(&program);

        // Step 2: compile plan
        let plan: ExecutionPlan = ctx
            .step("compile_plan", || {
                let prog = program.clone();
                async move { Ok(program_to_plan(&prog)) }
            })
            .await?;

        let plan_summary = summarize_plan(&plan);

        // Step 3: execute
        let execute_summary: ExecuteSummary = ctx
            .step("execute_program", || {
                let prog = program.clone();
                async move {
                    let executor = Executor::new(runner);
                    let output = executor.execute(&prog).map_err(map_exec_err)?;
                    let (produced, bytes) = match output {
                        Some(PipeValue::Bytes(b)) => (true, b.len()),
                        Some(PipeValue::Context(_)) => (true, 0),
                        None => (false, 0),
                    };
                    Ok(ExecuteSummary {
                        produced_output: produced,
                        output_bytes: bytes,
                    })
                }
            })
            .await?;

        Ok(RunResult {
            parse: parse_summary,
            plan: plan_summary,
            execute: execute_summary,
        })
    }
    .await;

    ctx.finalize(result)
}
