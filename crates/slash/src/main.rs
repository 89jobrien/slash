//! Command-line frontend for the Slash parser and executor.
//!
//! The binary executes a Slash program supplied as command-line text. `--list`
//! reports registered commands and builder methods, `--ast-json` prints the parsed
//! program without executing it, `--diagnostics=json` emits single-line JSON
//! diagnostics on stderr, and `--redact` filters final execution output
//! through the standard `obfsck` policy.

use std::io::Write as _;
use std::path::PathBuf;

use obfsck::{obfuscate_text, ObfuscationLevel};

use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, ExecutionError, Executor, PipeValue};
use slash_lib::parser::parse;
use slash_lib::registry::CommandRegistry;

const USAGE: &str = "\
usage: slash [--redact] [--diagnostics=json] <command-string>
       slash --list
       slash --ast-json <command-string>
       slash --version
       slash --help
";

fn main() {
    // TODO(config-host): load named workflows and external command definitions from configuration files.
    let args: Vec<String> = std::env::args().collect();

    if matches!(args.get(1).map(String::as_str), Some("--version" | "-V")) {
        println!("slash {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if matches!(args.get(1).map(String::as_str), Some("--help" | "-h")) {
        print!("{USAGE}");
        return;
    }

    // Check for --redact flag or SLASH_REDACT env var.
    let redact = args.iter().any(|a| a == "--redact")
        || std::env::var("SLASH_REDACT").is_ok_and(|v| v == "1" || v == "true");
    let list = args.iter().any(|a| a == "--list");
    let ast_json = args.iter().any(|a| a == "--ast-json");
    let diagnostics_json = args.iter().any(|a| a == "--diagnostics=json");

    if list {
        let registry = CommandRegistry::new(SlenvLoader::new(&PathBuf::from(".")));
        print_commands(&registry);
        return;
    }

    let cmd_args: Vec<&str> = args[1..]
        .iter()
        .filter(|a| {
            *a != "--redact" && *a != "--list" && *a != "--ast-json" && *a != "--diagnostics=json"
        })
        .map(|s| s.as_str())
        .collect();

    if cmd_args.is_empty() {
        eprint!("{USAGE}");
        eprintln!("  e.g. slash '/read(Cargo.toml) | /write(copy.toml)'");
        eprintln!("  env: SLASH_REDACT=1 for auto-redaction");
        std::process::exit(1);
    }

    let input = cmd_args.join(" ");

    let program = match parse(&input) {
        Ok(p) => p,
        Err(e) => {
            if diagnostics_json {
                eprintln!(
                    "{}",
                    serde_json::json!({
                        "diagnostic": "parse",
                        "message": e.to_string(),
                        "span": { "start": e.span().start, "end": e.span().end },
                        "token": e.token(),
                    })
                );
            } else {
                eprintln!("parse error: {e}");
            }
            std::process::exit(1);
        }
    };

    if ast_json {
        match serde_json::to_vec_pretty(&program) {
            Ok(mut json) => {
                json.push(b'\n');
                output(&json, false);
            }
            Err(error) => {
                eprintln!("serialization error: {error}");
                std::process::exit(1);
            }
        }
        return;
    }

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
        Err(e) => {
            if diagnostics_json {
                eprintln!(
                    "{}",
                    serde_json::json!({
                        "diagnostic": "execution",
                        "message": e.to_string(),
                    })
                );
            } else if matches!(e, ExecutionError::RedirectFailed { .. }) {
                eprintln!("redirect error: {e}");
            } else if matches!(e, ExecutionError::Cancelled) {
                eprintln!("error: execution cancelled");
            } else {
                eprintln!("error: {e}");
            }
            std::process::exit(1);
        }
    }
}

fn print_commands(registry: &CommandRegistry) {
    let mut commands: Vec<_> = registry.iter().collect();
    commands.sort_unstable_by(|left, right| left.name().cmp(right.name()));

    for command in commands {
        let methods = command
            .methods()
            .iter()
            .map(|method| {
                if method.takes_value {
                    format!(".{}(value)", method.name)
                } else {
                    format!(".{}", method.name)
                }
            })
            .collect::<Vec<_>>()
            .join(" ");

        if methods.is_empty() {
            println!("/{}", command.name());
        } else {
            println!("/{} {methods}", command.name());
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
