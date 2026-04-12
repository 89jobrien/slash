use std::io::Write as _;
use std::path::PathBuf;

use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, ExecutionError, Executor, PipeValue};
use slash_lib::parser::parse;
use slash_lib::registry::CommandRegistry;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: slash <command-string>");
        eprintln!("  e.g. slash '/read(Cargo.toml) | /echo'");
        std::process::exit(1);
    }

    let input = args[1..].join(" ");

    let program = match parse(&input) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("parse error: {e}");
            std::process::exit(1);
        }
    };

    let env = SlenvLoader::load(&PathBuf::from("."));
    let registry = CommandRegistry::new(env);
    let executor = Executor::new(registry);

    match executor.execute(&program) {
        Ok(Some(PipeValue::Bytes(b))) => {
            let _ = std::io::stdout().write_all(&b);
        }
        Ok(Some(PipeValue::Context(ctx))) => {
            println!("{}", ctx.to_json());
        }
        Ok(None) => {}
        Err(ExecutionError::Runner(msg)) => {
            eprintln!("error: {msg}");
            std::process::exit(1);
        }
        Err(ExecutionError::Redirect(msg)) => {
            eprintln!("redirect error: {msg}");
            std::process::exit(1);
        }
    }
}
