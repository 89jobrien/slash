//! Runs `/exec` subprocesses with optional piped input and verbose stderr.

use std::process::Command as Proc;
use std::process::Stdio;

use slash_lang::parser::ast::Arg;

use crate::command::{MethodDef, SlashCommand};
use crate::executor::{CommandOutput, ExecutionError, PipeValue};

/// Typed methods for `/exec`. Adding a variant here forces exhaustive handling in `execute`.
enum ExecMethod {
    Verbose,
}

impl TryFrom<&Arg> for ExecMethod {
    type Error = ExecutionError;
    fn try_from(arg: &Arg) -> Result<Self, Self::Error> {
        match arg.name.as_str() {
            "verbose" => Ok(Self::Verbose),
            other => Err(ExecutionError::Runner(format!(
                "/exec: unknown method '.{other}'"
            ))),
        }
    }
}

/// `/exec(command)` — run a shell command and capture output.
///
/// `/exec(cargo test)` — run, capture stdout/stderr.
/// `/exec(cargo test).verbose` — forward stderr to terminal in real time.
///
/// This is the only builtin that spawns a subprocess.
// TODO(exec-controls): support working directories, timeouts, and true incremental output streaming.
pub struct Exec;

impl SlashCommand for Exec {
    fn name(&self) -> &str {
        "exec"
    }

    fn methods(&self) -> &[MethodDef] {
        static METHODS: [MethodDef; 1] = [MethodDef::flag("verbose")];
        &METHODS
    }

    fn execute(
        &self,
        primary: Option<&str>,
        args: &[Arg],
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        let methods: Vec<ExecMethod> = args
            .iter()
            .map(ExecMethod::try_from)
            .collect::<Result<_, _>>()?;

        let cmd_str = primary.ok_or_else(|| {
            ExecutionError::Runner("/exec requires a command: /exec(cargo test)".into())
        })?;

        let stdin_bytes: Option<&[u8]> = match input {
            Some(PipeValue::Bytes(b)) => Some(b),
            Some(PipeValue::Context(ctx)) => {
                // Context will be serialized below; we can't borrow it here
                // because we need the json string to outlive this match.
                let _ = ctx;
                None
            }
            None => None,
        };

        // Serialize context input if present.
        let context_json: Option<String> = match input {
            Some(PipeValue::Context(ctx)) => Some(ctx.to_json()),
            _ => None,
        };

        let effective_stdin = stdin_bytes.or(context_json.as_deref().map(|s| s.as_bytes()));

        let stdin_cfg = if effective_stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        };

        let mut child = Proc::new("sh")
            .arg("-c")
            .arg(cmd_str)
            .stdin(stdin_cfg)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| ExecutionError::Runner(format!("/exec({}): {}", cmd_str, e)))?;

        if let Some(data) = effective_stdin {
            if let Some(mut stdin) = child.stdin.take() {
                use std::io::Write as _;
                let _ = stdin.write_all(data);
            }
        }

        let output = child
            .wait_with_output()
            .map_err(|e| ExecutionError::Runner(format!("/exec({}): {}", cmd_str, e)))?;

        let verbose = methods.iter().any(|m| matches!(m, ExecMethod::Verbose));
        if verbose && !output.stderr.is_empty() {
            use std::io::Write as _;
            let _ = std::io::stderr().write_all(&output.stderr);
        }

        let success = output.status.success();
        let stdout = if output.stdout.is_empty() {
            None
        } else {
            Some(output.stdout)
        };
        let stderr = if output.stderr.is_empty() {
            None
        } else {
            Some(output.stderr)
        };

        Ok(CommandOutput {
            stdout,
            stderr,
            success,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::Context;

    #[test]
    fn missing_command_is_an_error() {
        let exec = Exec;
        let result = exec.execute(None, &[], None);
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("requires a command")),
            _ => panic!("expected runner error"),
        }
    }

    #[test]
    fn unknown_method_is_an_error() {
        let exec = Exec;
        let bad = Arg {
            name: "bogus".to_string(),
            value: None,
        };
        let result = exec.execute(Some("true"), &[bad], None);
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("unknown method")),
            _ => panic!("expected runner error"),
        }
    }

    #[test]
    fn successful_command_captures_stdout() {
        let exec = Exec;
        let out = exec
            .execute(Some("echo hello"), &[], None)
            .expect("exec should succeed");
        assert!(out.success);
        let stdout = String::from_utf8(out.stdout.expect("expected stdout")).expect("utf8");
        assert_eq!(stdout.trim(), "hello");
    }

    #[test]
    fn nonzero_exit_reports_failure() {
        let exec = Exec;
        let out = exec
            .execute(Some("exit 1"), &[], None)
            .expect("exec should not hard-fail");
        assert!(!out.success);
    }

    #[test]
    fn captures_stderr_output() {
        let exec = Exec;
        let out = exec
            .execute(Some("echo oops 1>&2"), &[], None)
            .expect("exec should succeed");
        let stderr = String::from_utf8(out.stderr.expect("expected stderr")).expect("utf8");
        assert_eq!(stderr.trim(), "oops");
    }

    #[test]
    fn verbose_flag_is_accepted_and_still_forwards_stderr() {
        let exec = Exec;
        let verbose = Arg {
            name: "verbose".to_string(),
            value: None,
        };
        let out = exec
            .execute(Some("echo loud 1>&2"), &[verbose], None)
            .expect("exec should succeed");
        let stderr = String::from_utf8(out.stderr.expect("expected stderr")).expect("utf8");
        assert_eq!(stderr.trim(), "loud");
    }

    #[test]
    fn piped_bytes_input_is_forwarded_to_stdin() {
        let exec = Exec;
        let input = PipeValue::Bytes(b"piped-data".to_vec());
        let out = exec
            .execute(Some("cat"), &[], Some(&input))
            .expect("exec should succeed");
        let stdout = String::from_utf8(out.stdout.expect("expected stdout")).expect("utf8");
        assert_eq!(stdout, "piped-data");
    }

    #[test]
    fn context_input_is_serialized_to_stdin_as_json() {
        let exec = Exec;
        let mut ctx = Context::new();
        ctx.set("key", "value".into());
        let input = PipeValue::Context(ctx);
        let out = exec
            .execute(Some("cat"), &[], Some(&input))
            .expect("exec should succeed");
        let stdout = String::from_utf8(out.stdout.expect("expected stdout")).expect("utf8");
        assert!(stdout.contains("\"key\":\"value\""));
    }
}
