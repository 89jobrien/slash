//! Demonstrates parsing and executing a slash pipeline using the built-in
//! `CommandRegistry` and `Executor`.
//!
//! Run with: `cargo run -p slash-lib --example basic_pipeline`

use slash_lang::parser::parse;
use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, Executor, PipeValue};
use slash_lib::registry::CommandRegistry;

fn main() {
    // A registry backed by an empty env loader (no .slenv file needed).
    let env = SlenvLoader::empty();
    let registry = CommandRegistry::new(env);
    let executor = Executor::new(registry);

    // --- Single command ---
    let prog = parse("/echo(hello world)").expect("parse failed");
    let result = executor.execute(&prog).expect("execution failed");
    print_output("echo", result);

    // --- Pipe: echo | write to temp, then read back ---
    let tmp = std::env::temp_dir().join("slash_basic_example.txt");
    let write_prog =
        parse(&format!("/echo(piped content) | /write({})", tmp.display())).expect("parse failed");
    executor.execute(&write_prog).expect("write failed");

    let read_prog = parse(&format!("/read({})", tmp.display())).expect("parse failed");
    let result = executor.execute(&read_prog).expect("read failed");
    print_output("read back", result);

    conditional_sections(&executor);

    let _ = std::fs::remove_file(&tmp);
    println!("\nDone.");
}

/// Conditional demos need a soft-failing command; `/exec` is the only
/// builtin that soft-fails, and it requires the opt-in `exec` feature.
#[cfg(feature = "exec")]
fn conditional_sections(executor: &Executor<CommandRegistry>) {
    // --- Conditional: &&  (only runs second command if first succeeds) ---
    let cond = parse("/exec(true) && /echo(first succeeded)").expect("parse failed");
    let result = executor.execute(&cond).expect("execution failed");
    print_output("conditional &&", result);

    // --- Conditional: || (only runs second command if first fails) ---
    let or_prog = parse("/exec(false) || /echo(fallback ran)").expect("parse failed");
    let result = executor.execute(&or_prog).expect("execution failed");
    print_output("fallback ||", result);
}

#[cfg(not(feature = "exec"))]
fn conditional_sections(_executor: &Executor<CommandRegistry>) {
    println!("\n[conditional &&/||] skipped: /exec requires the `exec` feature");
}

fn print_output(label: &str, val: Option<PipeValue>) {
    match val {
        Some(PipeValue::Bytes(b)) => {
            println!("[{label}] {}", String::from_utf8_lossy(&b).trim_end());
        }
        Some(PipeValue::Context(ctx)) => {
            println!("[{label}] context: {:?}", ctx);
        }
        None => println!("[{label}] (no output)"),
    }
}
