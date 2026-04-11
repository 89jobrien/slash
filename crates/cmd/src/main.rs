use slash_lib::executor::{CommandOutput, CommandRunner, Execute, ExecutionError, Executor, PipeValue};
use slash_lib::parser::ast::Command;
use slash_lib::parser::parse;

// ============================================================================
// ADAPTER: EchoRunner
// ============================================================================

/// A [`CommandRunner`] that prints each dispatched command to stdout and
/// always returns success with no output.
///
/// This is the composition-root adapter for the CLI demo. Replace it with a
/// real dispatcher (process spawner, hook registry, etc.) to implement
/// actual command execution.
struct EchoRunner;

impl CommandRunner for EchoRunner {
    fn run(&self, cmd: &Command, input: Option<&PipeValue>) -> Result<CommandOutput, ExecutionError> {
        let input_desc = match input {
            None => String::new(),
            Some(PipeValue::Bytes(b)) => format!(" [stdin: {} bytes]", b.len()),
            Some(PipeValue::Context(_)) => " [stdin: context]".to_string(),
        };

        let args_desc = if cmd.args.is_empty() {
            String::new()
        } else {
            let pairs: Vec<String> = cmd
                .args
                .iter()
                .map(|a| match &a.value {
                    Some(v) => format!("{}={}", a.name, v),
                    None => a.name.clone(),
                })
                .collect();
            format!(" ({})", pairs.join(", "))
        };

        println!(
            "/{}{args}  priority={:?}  urgency={:?}  verbosity={:+}{input}",
            cmd.name,
            cmd.priority,
            cmd.urgency,
            cmd.verbosity,
            args = args_desc,
            input = input_desc,
        );

        Ok(CommandOutput { stdout: None, stderr: None, success: true })
    }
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

    let executor = Executor::new(EchoRunner);
    if let Err(e) = executor.execute(&program) {
        eprintln!("execution error: {:?}", e);
        std::process::exit(1);
    }
}
