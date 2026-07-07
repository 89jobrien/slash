//! Demonstrates compiling a parsed `Program` into an `ExecutionPlan` via
//! `slash-core`'s `program_to_plan`.
//!
//! An `ExecutionPlan` is a flat `Vec<ExecutionStep>` — the crux integration
//! layer uses it for deterministic, replay-friendly orchestration.
//!
//! Run with: `cargo run -p slash-lib --example execution_plan`

use slash_core::plan::{program_to_plan, ExecutionStep};
use slash_lang::parser::parse;

fn main() {
    let examples = [
        "/echo(hello)",
        "/read(file.txt) | /write(out.txt)",
        "/exec(make) && /echo(build ok) || /echo(build failed)",
        "/foo? | /bar? | /baz",
    ];

    for src in &examples {
        let prog = parse(src).expect("parse failed");
        let plan = program_to_plan(&prog);

        println!("── {src}");
        for (i, step) in plan.steps.iter().enumerate() {
            let label = match step {
                ExecutionStep::Sequential { command } => format!("Sequential({command})"),
                ExecutionStep::ErrorRecovery { command } => format!("ErrorRecovery({command})"),
                ExecutionStep::Pipe { command } => format!("Pipe({command})"),
                ExecutionStep::PipeErr { command } => format!("PipeErr({command})"),
                ExecutionStep::ContextAccumulation { commands } => {
                    format!("ContextAccumulation({})", commands.join(", "))
                }
            };
            println!("  [{i}] {label}");
        }
        if plan.has_optional {
            println!("  (has optional chain)");
        }
        if plan.has_error_recovery {
            println!("  (has error recovery)");
        }

        // Plans round-trip through JSON — useful for caching and replay.
        let json = plan.to_json().expect("serialize failed");
        let restored =
            slash_core::plan::ExecutionPlan::from_json(&json).expect("deserialize failed");
        assert_eq!(
            plan.steps.len(),
            restored.steps.len(),
            "round-trip mismatch"
        );
        println!("  ✓ JSON round-trip ({} bytes)\n", json.len());
    }
}
