//! Command-line frontend for the Slash parser and executor.
//!
//! The binary executes a Slash program supplied as command-line text. `--list`
//! reports registered commands and builder methods, `--ast-json` prints the parsed
//! program without executing it, and `--redact` filters final execution output
//! through the standard `obfsck` policy.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use obfsck::{obfuscate_text, ObfuscationLevel};

use slash_lib::config::{self, LoadedCommands};
use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, ExecutionError, Executor, PipeValue, WorkflowRunner};
use slash_lib::parser::parse;
use slash_lib::registry::CommandRegistry;

fn main() {
    // TODO(structured-diagnostics): add machine-readable parse and execution error output.
    let args: Vec<String> = std::env::args().collect();

    if args.len() <= 1 {
        slash_repl::run();
        return;
    }

    if matches!(args.get(1).map(String::as_str), Some("--version" | "-V")) {
        println!("slash {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    // Check for --redact flag or SLASH_REDACT env var.
    let redact = args.iter().any(|a| a == "--redact")
        || std::env::var("SLASH_REDACT").is_ok_and(|v| v == "1" || v == "true");
    let list = args.iter().any(|a| a == "--list");
    let ast_json = args.iter().any(|a| a == "--ast-json");
    let config_flag = args
        .iter()
        .position(|a| a == "--config")
        .and_then(|i| args.get(i + 1).cloned());

    let loaded = load_commands_or_exit(config_flag.as_deref());

    if list {
        let mut registry = CommandRegistry::new(SlenvLoader::new(&PathBuf::from(".")));
        for primitive in loaded.primitives {
            registry.register(Box::new(primitive));
        }
        print_commands(&registry);
        return;
    }

    let cmd_args: Vec<&str> = args[1..]
        .iter()
        .filter(|a| *a != "--redact" && *a != "--list" && *a != "--ast-json")
        .filter(|a| a.as_str() != config_flag.as_deref().unwrap_or("\0"))
        .filter(|a| *a != "--config")
        .map(|s| s.as_str())
        .collect();

    if cmd_args.is_empty() {
        eprintln!("usage: slash [--redact] [--config <path>] <command-string>");
        eprintln!("       slash --list");
        eprintln!("       slash --ast-json <command-string>");
        eprintln!("       slash                 (no args) launch the interactive REPL");
        eprintln!("  e.g. slash '/read(Cargo.toml) | /echo'");
        eprintln!("  env: SLASH_REDACT=1 for auto-redaction, SLASH_CONFIG=<path> for config");
        eprintln!("  in the REPL, type /help for a list of commands");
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
    let mut registry = CommandRegistry::new(env);
    for primitive in loaded.primitives {
        registry.register(Box::new(primitive));
    }
    let workflow_runner = WorkflowRunner::new(registry, loaded.workflows);
    let executor = Executor::new(workflow_runner);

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

/// Resolves and loads `--config <path>` / `SLASH_CONFIG`, falling back to discovering
/// `slash.toml` upward from the current directory. Returns empty `LoadedCommands`
/// (identical to today's behavior) when no config file is found; exits the process
/// with an error message when a config file is found but fails to load.
fn load_commands_or_exit(explicit_config: Option<&str>) -> LoadedCommands {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let override_path = explicit_config
        .map(PathBuf::from)
        .or_else(|| std::env::var("SLASH_CONFIG").ok().map(PathBuf::from));

    let Some(path) = config::resolve_config_path(&cwd, override_path.as_deref().map(Path::new))
    else {
        return LoadedCommands {
            workflows: std::collections::HashMap::new(),
            primitives: Vec::new(),
        };
    };

    let loaded = config::load_config(&path).and_then(config::build);
    match loaded {
        Ok(loaded) => loaded,
        Err(e) => {
            eprintln!("config error ({}): {e}", path.display());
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
