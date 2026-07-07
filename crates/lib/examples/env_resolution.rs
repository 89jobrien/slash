//! Demonstrates `$VAR` / `${VAR}` resolution via `SlenvLoader`.
//!
//! The loader resolves variables in priority order:
//!   1. `.slenv` (if present in the given dir)
//!   2. `.env`
//!   3. `dotenvx get KEY` (if dotenvx is on PATH)
//!   4. Process environment
//!
//! Run with: `cargo run -p slash-lib --example env_resolution`

use slash_lang::parser::parse;
use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, Executor, PipeValue};
use slash_lib::registry::CommandRegistry;

fn main() {
    // --- Resolution from an in-memory map (no file I/O) ---
    let mut env = SlenvLoader::empty();
    env.insert_mut("GREETING", "hello");
    env.insert_mut("TARGET", "slash");

    let registry = CommandRegistry::new(env);
    let executor = Executor::new(registry);

    let prog = parse("/echo($GREETING, ${TARGET}!)").expect("parse failed");
    let result = executor.execute(&prog).expect("execution failed");
    if let Some(PipeValue::Bytes(b)) = result {
        println!("in-memory vars: {}", String::from_utf8_lossy(&b).trim_end());
    }

    // --- Fallback to process environment ---
    let env2 = SlenvLoader::empty(); // no inserted vars
    let registry2 = CommandRegistry::new(env2);
    let executor2 = Executor::new(registry2);

    // $HOME is always set in the process environment.
    let prog2 = parse("/echo($HOME)").expect("parse failed");
    let result2 = executor2.execute(&prog2).expect("execution failed");
    if let Some(PipeValue::Bytes(b)) = result2 {
        println!(
            "process env $HOME: {}",
            String::from_utf8_lossy(&b).trim_end()
        );
    }

    // --- Resolution from a .slenv file on disk ---
    let tmp_dir = std::env::temp_dir().join("slash_env_example");
    std::fs::create_dir_all(&tmp_dir).unwrap();
    std::fs::write(tmp_dir.join(".slenv"), "COLOR=cyan\nFRUIT=mango\n").unwrap();

    let env3 = SlenvLoader::new(&tmp_dir);
    let registry3 = CommandRegistry::new(env3);
    let executor3 = Executor::new(registry3);

    let prog3 = parse("/echo($COLOR $FRUIT)").expect("parse failed");
    let result3 = executor3.execute(&prog3).expect("execution failed");
    if let Some(PipeValue::Bytes(b)) = result3 {
        println!(".slenv file: {}", String::from_utf8_lossy(&b).trim_end());
    }

    std::fs::remove_dir_all(&tmp_dir).ok();
}
