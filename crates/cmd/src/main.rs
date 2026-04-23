use std::io::Write as _;
use std::path::PathBuf;

use obfsck::{obfuscate_text, ObfuscationLevel};

use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, ExecutionError, Executor, PipeValue};
use slash_lib::parser::parse;
use slash_lib::registry::CommandRegistry;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Check for --redact flag or SLASH_REDACT env var.
    let redact = args.iter().any(|a| a == "--redact")
        || std::env::var("SLASH_REDACT").is_ok_and(|v| v == "1" || v == "true");

    let cmd_args: Vec<&str> = args[1..]
        .iter()
        .filter(|a| *a != "--redact")
        .map(|s| s.as_str())
        .collect();

    if cmd_args.is_empty() {
        eprintln!("usage: slash [--redact] <command-string>");
        eprintln!("  e.g. slash '/read(Cargo.toml) | /echo'");
        eprintln!("  env: SLASH_REDACT=1 for auto-redaction");
        std::process::exit(1);
    }

    let input = cmd_args.join(" ");

    let program = match parse(&input) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("parse error: {e}");
            std::process::exit(1);
        }
    };

    let env = SlenvLoader::new(&PathBuf::from("."));
    let registry = CommandRegistry::new(env);
    let executor = Executor::new(registry);

    match executor.execute(&program) {
        Ok(Some(PipeValue::Bytes(b))) => {
            output(&b, redact);
        }
        Ok(Some(PipeValue::Context(ctx))) => {
            let json = ctx.to_json();
            output(json.as_bytes(), redact);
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

/// Write output to stdout, optionally redacting secrets via obfsck.
fn output(data: &[u8], redact: bool) {
    if redact {
        let text = String::from_utf8_lossy(data);
        let (redacted, _) = obfuscate_text(&text, ObfuscationLevel::Standard);
        let _ = std::io::stdout().write_all(redacted.as_bytes());
    } else {
        let _ = std::io::stdout().write_all(data);
    }
}
