use std::io::Write as _;
use std::process::{Command as Proc, Stdio};

use slash_lib::executor::{CommandOutput, CommandRunner, Execute, ExecutionError, Executor, PipeValue};
use slash_lib::parser::ast::{Command, Urgency};
use slash_lib::parser::parse;

// ============================================================================
// ADAPTER: ProcessRunner
// ============================================================================

/// A [`CommandRunner`] that dispatches each slash command to an OS process.
///
/// # Resolution
///
/// For a command named `foo`, the runner first tries `slash-foo` on PATH,
/// then falls back to `foo`. This follows the git-subcommand convention:
/// namespaced binaries are preferred but not required.
///
/// # Arguments
///
/// Builder-chain args are mapped to CLI flags:
/// - `.key(value)` → `--key=value`
/// - `.flag` (no value) → `--flag`
///
/// Verbosity suffixes are appended:
/// - `+` → `--verbose`
/// - `-` → `--quiet`
///
/// # Environment
///
/// `SLASH_URGENCY` is set to `none`, `low`, `medium`, or `high` so processes
/// can inspect it if they care.
///
/// # Pipes
///
/// Piped input (`PipeValue::Bytes` or serialized `PipeValue::Context`) is
/// written to the process's stdin.
///
/// # Exit codes
///
/// A zero exit code is success. Non-zero is failure and controls `&&`/`||`
/// branching. The process's stderr is captured and forwarded to the caller's
/// stderr, and is also available for `|&` merging.
struct ProcessRunner;

impl CommandRunner for ProcessRunner {
    fn run(&self, cmd: &Command, input: Option<&PipeValue>) -> Result<CommandOutput, ExecutionError> {
        let binary = resolve_binary(&cmd.name);

        let mut args: Vec<String> = cmd
            .args
            .iter()
            .map(|a| match &a.value {
                Some(v) => format!("--{}={}", a.name, v),
                None => format!("--{}", a.name),
            })
            .collect();

        if cmd.verbosity > 0 {
            args.push("--verbose".to_string());
        } else if cmd.verbosity < 0 {
            args.push("--quiet".to_string());
        }

        let urgency = match cmd.urgency {
            Urgency::None => "none",
            Urgency::Low => "low",
            Urgency::Medium => "medium",
            Urgency::High => "high",
        };

        let stdin_bytes: Option<Vec<u8>> = match input {
            None => None,
            Some(PipeValue::Bytes(b)) => Some(b.clone()),
            Some(PipeValue::Context(ctx)) => Some(ctx.to_json().into_bytes()),
        };

        let stdin_cfg = if stdin_bytes.is_some() { Stdio::piped() } else { Stdio::null() };

        let mut child = Proc::new(&binary)
            .args(&args)
            .env("SLASH_URGENCY", urgency)
            .stdin(stdin_cfg)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .or_else(|_| {
                // Fallback: try the bare name if the namespaced binary was not found.
                Proc::new(&cmd.name)
                    .args(&args)
                    .env("SLASH_URGENCY", urgency)
                    .stdin(if stdin_bytes.is_some() { Stdio::piped() } else { Stdio::null() })
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
            })
            .map_err(|e| ExecutionError::Runner(format!("/{}: {}", cmd.name, e)))?;

        if let Some(bytes) = stdin_bytes {
            if let Some(mut stdin) = child.stdin.take() {
                stdin
                    .write_all(&bytes)
                    .map_err(|e| ExecutionError::Runner(e.to_string()))?;
            }
        }

        let output = child
            .wait_with_output()
            .map_err(|e| ExecutionError::Runner(e.to_string()))?;

        // Forward the process's stderr to our own stderr.
        if !output.stderr.is_empty() {
            let _ = std::io::stderr().write_all(&output.stderr);
        }

        let success = output.status.success();
        let stdout = if output.stdout.is_empty() { None } else { Some(output.stdout) };
        let stderr = if output.stderr.is_empty() { None } else { Some(output.stderr) };

        Ok(CommandOutput { stdout, stderr, success })
    }
}

/// Returns the preferred binary name for a slash command.
///
/// Tries `slash-{name}` first; the spawn call will fall back to `{name}` if
/// the namespaced binary is not found.
fn resolve_binary(name: &str) -> String {
    format!("slash-{name}")
}

// ============================================================================
// COMPOSITION ROOT
// ============================================================================

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: slash <command-string>");
        eprintln!("  e.g. slash '/Build.target(release)! | /test && /deploy'");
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

    let executor = Executor::new(ProcessRunner);
    match executor.execute(&program) {
        Ok(_) => {}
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
