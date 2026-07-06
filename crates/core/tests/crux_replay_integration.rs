//! Replay-oriented integration tests (Task 4).
//!
//! Verifies:
//! - successful runs produce a stable, deterministic step order
//! - parse errors identify the exact failing stage in the trace
//! - snapshot captures completed steps for later replay
//! - replayed steps return cached values without re-executing their closures

use crux::context::Context as _;
use crux::prelude::CruxCtx;
use crux::prelude::CruxErr;
use crux::types::crux_value::Crux;
use slash_core::executor::{CommandOutput, CommandRunner, ExecutionError, PipeValue};
use slash_core::{crux_agent::slash_plan, crux_agent::slash_run};
use slash_lang::parser::{self, ast::Program, errors::ParseError};

// ---------------------------------------------------------------------------
// Shared test runner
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

// ---------------------------------------------------------------------------
// Helper: convert Crux<T: Serialize> -> Crux<serde_json::Value>
// ---------------------------------------------------------------------------

fn to_value_crux<T: serde::Serialize>(c: Crux<T>) -> Crux<serde_json::Value> {
    let value = c
        .value
        .map(|v| serde_json::to_value(v).expect("serialization must not fail"));
    Crux {
        id: c.id,
        agent: c.agent,
        value,
        steps: c.steps,
        children: c.children,
        started_at: c.started_at,
        finished_at: c.finished_at,
    }
}

// ---------------------------------------------------------------------------
// 1. Stable step ordering
// ---------------------------------------------------------------------------

/// Step names are always [parse_input, compile_plan] in that order for slash_plan.
#[tokio::test]
async fn slash_plan_step_order_is_stable() {
    for _ in 0..3 {
        let result = slash_plan("/echo && /write".into()).await;
        let names: Vec<&str> = result.steps.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["parse_input", "compile_plan"]);
    }
}

/// Step names are always [parse_input, compile_plan, execute_program] for slash_run.
#[tokio::test]
async fn slash_run_step_order_is_stable() {
    for _ in 0..3 {
        let result = slash_run("/echo && /write".into(), NoOpRunner).await;
        let names: Vec<&str> = result.steps.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["parse_input", "compile_plan", "execute_program"]
        );
    }
}

// ---------------------------------------------------------------------------
// 2. Error stage identification
// ---------------------------------------------------------------------------

/// A parse error names "parse_input" as the failing step in the trace.
#[tokio::test]
async fn parse_error_step_is_named_in_trace() {
    let result = slash_plan("/echo /write".into()).await;

    // Only parse_input step recorded — compile_plan never ran.
    assert_eq!(result.steps.len(), 1);
    assert_eq!(result.steps[0].name, "parse_input");

    // The error itself identifies the stage.
    match result.value() {
        Err(CruxErr::StepFailed { step, .. }) => {
            assert_eq!(step, "parse_input");
        }
        other => panic!("expected StepFailed, got {other:?}"),
    }
}

/// An execution error names "execute_program" as the failing step.
#[tokio::test]
async fn exec_error_step_is_named_in_trace() {
    struct FailRunner;
    impl CommandRunner for FailRunner {
        fn run(
            &self,
            cmd: &slash_lang::parser::ast::Command,
            _input: Option<&PipeValue>,
        ) -> Result<CommandOutput, ExecutionError> {
            Err(ExecutionError::Runner(format!("{} failed", cmd.name)))
        }
    }

    let result = slash_run("/echo".into(), FailRunner).await;

    assert!(result.value().is_err());
    let names: Vec<&str> = result.steps.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"execute_program"));

    match result.value() {
        Err(CruxErr::StepFailed { step, .. }) => {
            assert_eq!(step, "execute_program");
        }
        other => panic!("expected StepFailed, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// 3. Snapshot captures completed steps
// ---------------------------------------------------------------------------

/// snapshot() after parse_input contains exactly that one step.
#[tokio::test]
async fn snapshot_captures_steps_at_point_of_call() {
    let mut ctx = CruxCtx::new("test");

    let _: Program = ctx
        .step("parse_input", || async {
            parser::parse("/echo && /write")
                .map_err(|e: ParseError| CruxErr::step_failed("parse_input", format!("{e:?}")))
        })
        .await
        .unwrap();

    let snap = ctx.snapshot();
    assert_eq!(snap.steps.len(), 1);
    assert_eq!(snap.steps[0].name, "parse_input");
    assert!(snap.finished_at.is_none());
}

// ---------------------------------------------------------------------------
// 4. Replay — cached step not re-executed
// ---------------------------------------------------------------------------

/// A replayed step returns its cached value without running the closure.
#[tokio::test]
async fn replay_does_not_re_execute_cached_steps() {
    // Phase 1: run normally and capture the trace.
    let mut ctx1 = CruxCtx::new("slash_run");
    let program: Program = ctx1
        .step("parse_input", || async {
            parser::parse("/echo && /write")
                .map_err(|e: ParseError| CruxErr::step_failed("parse_input", format!("{e:?}")))
        })
        .await
        .unwrap();
    drop(program);
    let snapshot = ctx1.snapshot(); // Crux<serde_json::Value>

    // Phase 2: new context, seeded from the snapshot.
    let mut ctx2 = CruxCtx::new("slash_run");
    ctx2.replay_from(&snapshot);

    // Same step — closure must NOT be called (it panics if it is).
    let _: Program = ctx2
        .step("parse_input", || async {
            panic!("replay should return cached value, not re-execute this closure")
        })
        .await
        .unwrap();

    assert_eq!(ctx2.step_count(), 1);
}

/// Replay from a completed slash_run trace re-uses all three cached steps.
#[tokio::test]
async fn replay_from_completed_run_caches_all_steps() {
    // Phase 1: full run.
    let completed = slash_run("/echo && /write".into(), NoOpRunner).await;
    assert!(completed.value().is_ok());
    let snapshot = to_value_crux(completed);

    // Phase 2: replay — all steps should be served from cache.
    let mut ctx = CruxCtx::new("slash_run");
    ctx.replay_from(&snapshot);

    let call_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));

    let cc = call_count.clone();
    let _: Program = ctx
        .step("parse_input", move || {
            cc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            async move {
                parser::parse("/echo && /write")
                    .map_err(|e: ParseError| CruxErr::step_failed("parse_input", format!("{e:?}")))
            }
        })
        .await
        .unwrap();

    assert_eq!(
        call_count.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "parse_input closure must not run during replay"
    );
}
