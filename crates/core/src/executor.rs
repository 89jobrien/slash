//! Defines execution ports and orchestration for parsed Slash programs.

use serde_json::Value;
use slash_lang::parser::ast::{Command, Op, Program, Redirection};
use slashcrux::ExecutionContext;

// ============================================================================
// DOMAIN TYPES
// ============================================================================

/// Accumulated context passed through a chain of optional commands.
///
/// Re-exported from `slashcrux` — maps command names to their string output
/// (`None` if the command produced no output). The context is serialized to
/// JSON and passed as stdin to the first non-optional command that terminates
/// the chain.
pub type Context = ExecutionContext;

/// Value flowing through a pipe between commands within a pipeline.
pub enum PipeValue {
    /// Raw bytes from a non-optional command's stdout (or stdout+stderr for `|&`).
    Bytes(Vec<u8>),
    /// Accumulated context from a chain of optional commands, ready to be
    /// serialized to JSON and passed to the terminal non-optional command.
    Context(Context),
}

// TODO(optional-context-output): return Context when an optional chain has no terminal command.

/// The output of running a single command via [`CommandRunner`].
pub struct CommandOutput {
    /// The command's stdout, if any.
    pub stdout: Option<Vec<u8>>,
    /// The command's stderr, if any. Included in the next command's input when
    /// the preceding pipe operator is `|&`.
    pub stderr: Option<Vec<u8>>,
    /// Whether the command succeeded. Controls `&&`/`||` branching.
    pub success: bool,
    /// Process exit code when the command ran a subprocess; `None` otherwise.
    pub exit_code: Option<i32>,
}

impl CommandOutput {
    /// Successful output with stdout bytes.
    pub fn with_stdout(data: Vec<u8>) -> Self {
        Self {
            stdout: Some(data),
            stderr: None,
            success: true,
            exit_code: None,
        }
    }

    /// Successful output with no data.
    pub fn ok() -> Self {
        Self {
            stdout: None,
            stderr: None,
            success: true,
            exit_code: Some(0),
        }
    }

    /// Output from a subprocess that exited with `exit_code`.
    pub fn exited(stdout: Option<Vec<u8>>, stderr: Option<Vec<u8>>, exit_code: i32) -> Self {
        Self {
            stdout,
            stderr,
            success: exit_code == 0,
            exit_code: Some(exit_code),
        }
    }
}

/// Errors that can occur during execution.
#[derive(Debug)]
pub enum ExecutionError {
    /// No registered command matches the (normalized) command name.
    UnknownCommand { command: String },
    /// A builder method is not declared by the command.
    InvalidMethod {
        command: String,
        method: String,
        valid_methods: Vec<String>,
    },
    /// A command failed hard (as opposed to soft `success: false`).
    CommandFailed { command: String, message: String },
    /// Output redirection failed (e.g., could not open or write the file).
    RedirectFailed { path: String, message: String },
    /// Cooperative cancellation was requested between commands/pipelines.
    Cancelled,
    /// The capability policy denied this operation.
    PolicyDenied { command: String, detail: String },
    /// A variable reference could not be resolved (strict resolution mode).
    UnresolvedVariable { key: String },
}

impl std::fmt::Display for ExecutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownCommand { command } => write!(f, "unknown command: /{command}"),
            Self::InvalidMethod {
                command,
                method,
                valid_methods,
            } => {
                let valid = if valid_methods.is_empty() {
                    "(none)".to_string()
                } else {
                    valid_methods.join(", ")
                };
                write!(
                    f,
                    "/{command}: unknown method '.{method}' — valid methods: {valid}"
                )
            }
            Self::CommandFailed { command, message } => write!(f, "/{command}: {message}"),
            Self::RedirectFailed { path, message } => {
                write!(f, "redirect failed for {path}: {message}")
            }
            Self::Cancelled => write!(f, "execution cancelled"),
            Self::PolicyDenied { command, detail } => {
                write!(f, "/{command}: policy denied: {detail}")
            }
            Self::UnresolvedVariable { key } => write!(f, "unresolved variable: ${key}"),
        }
    }
}

impl std::error::Error for ExecutionError {}

// ============================================================================
// OUTPUT SINK PORT
// ============================================================================

/// Port: writes output bytes to a destination (file, buffer, etc.).
///
/// Injected into [`Executor`] so that redirect semantics (`>`, `>>`) can be
/// tested without real filesystem I/O.
pub trait OutputSink {
    /// Writes `data` to `path`, replacing any existing contents.
    ///
    /// # Errors
    ///
    /// Returns [`ExecutionError`] when the destination cannot be opened or
    /// written.
    fn write_truncate(&self, path: &str, data: &[u8]) -> Result<(), ExecutionError>;
    /// Appends `data` to `path`, creating the destination when needed.
    ///
    /// # Errors
    ///
    /// Returns [`ExecutionError`] when the destination cannot be opened or
    /// written.
    fn write_append(&self, path: &str, data: &[u8]) -> Result<(), ExecutionError>;
}

/// Adapter: writes to the real filesystem using `std::fs`.
pub struct FsOutputSink;

impl OutputSink for FsOutputSink {
    fn write_truncate(&self, path: &str, data: &[u8]) -> Result<(), ExecutionError> {
        std::fs::write(path, data).map_err(|e| ExecutionError::RedirectFailed {
            path: path.to_string(),
            message: e.to_string(),
        })
    }

    fn write_append(&self, path: &str, data: &[u8]) -> Result<(), ExecutionError> {
        use std::io::Write as _;
        let err = |e: std::io::Error| ExecutionError::RedirectFailed {
            path: path.to_string(),
            message: e.to_string(),
        };
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(err)?;
        file.write_all(data).map_err(err)
    }
}

// ============================================================================
// PORTS (TRAITS)
// ============================================================================

/// Port: dispatches a single slash command and returns its output.
///
/// Implement this trait to define what each command actually does. The
/// orchestration engine ([`Executor`]) handles `&&`/`||`/`|`/`|&` semantics,
/// optional-pipe context accumulation, and redirection; this trait handles
/// only individual command dispatch.
///
/// # Contract
///
/// - `cmd.name` is the normalized, lowercase command name.
/// - `input` is the pipe value arriving from the left, if any.
/// - Returning `Ok` with `success: false` is a *soft* failure — the executor
///   uses it for `&&`/`||` branching but does not propagate it as an error.
/// - Returning `Err` is a *hard* failure that aborts execution immediately.
pub trait CommandRunner {
    /// Runs one command with optional piped input and returns its output.
    ///
    /// # Errors
    ///
    /// Returns [`ExecutionError`] for dispatch failures or command errors that
    /// should abort the program rather than participate in `&&`/`||` branching.
    fn run(
        &self,
        cmd: &Command,
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError>;

    /// Resolve a redirection target before the sink writes to it.
    /// Default: identity (target used literally). The registry overrides
    /// this to expand `$VAR` references like other arguments.
    fn resolve_redirect(&self, target: &str) -> String {
        target.to_string()
    }
}

/// Port: runs a complete parsed [`Program`] and returns the final output, if any.
pub trait Execute {
    /// Runs a parsed program and returns its final pipe value, if any.
    ///
    /// # Errors
    ///
    /// Returns [`ExecutionError`] when command dispatch or output redirection
    /// fails. Soft command failures remain successful return values and control
    /// conditional execution internally.
    fn execute(&self, program: &Program) -> Result<Option<PipeValue>, ExecutionError>;
}

/// Port: observes parsed command metadata (priority, urgency, verbosity,
/// optionality, test IDs) before each command runs. The executor itself does
/// not act on metadata; hosts use this hook for scheduling, logging, or
/// policy decisions.
pub trait MetadataPolicy {
    fn on_command(&self, cmd: &Command);
}

/// Default [`MetadataPolicy`]: ignores all command metadata.
pub struct NoopMetadataPolicy;

impl MetadataPolicy for NoopMetadataPolicy {
    fn on_command(&self, _cmd: &Command) {}
}

// TODO(streaming-runtime): add incremental execution events and cooperative cancellation.
// TODO(execution-tracing): expose structured command, branch, redirect, and context lifecycle events.

// ============================================================================
// ORCHESTRATION ENGINE
// ============================================================================

/// Orchestration engine that walks a [`Program`] AST and applies shell-like
/// execution semantics.
///
/// Generic over [`CommandRunner`] (command dispatch) and [`OutputSink`]
/// (redirect I/O) so both concerns are pluggable. The composition root wires
/// in concrete adapters; tests inject doubles without touching real files.
///
/// # Semantics
///
/// - `&&` / `||` — gate the next pipeline on success and forward the previous output when it runs.
/// - Pipeline success (pipefail): a pipeline succeeds only if every non-optional
///   command succeeds; optional-command failures never fail a pipeline.
/// - `|` — pipe stdout of one command into the next.
/// - `|&` — pipe stdout + stderr of one command into the next.
/// - `?` suffix — marks a command as optional; optional commands in sequence
///   accumulate their outputs into a [`Context`], which is serialized as JSON
///   and passed to the first non-optional command that follows.
/// - `>` / `>>` — redirect the final command's stdout to a file via [`OutputSink`].
pub struct Executor<R: CommandRunner, S: OutputSink = FsOutputSink> {
    runner: R,
    pub(crate) sink: S,
    metadata_policy: Box<dyn MetadataPolicy>,
}

// TODO(capability-sandbox): scope filesystem, environment, and subprocess access for agent execution.

impl<R: CommandRunner> Executor<R, FsOutputSink> {
    /// Create an executor with real filesystem redirect support.
    pub fn new(runner: R) -> Self {
        Self {
            runner,
            sink: FsOutputSink,
            metadata_policy: Box::new(NoopMetadataPolicy),
        }
    }
}

impl<R: CommandRunner, S: OutputSink> Executor<R, S> {
    /// Create an executor with a custom [`OutputSink`].
    pub fn with_sink(runner: R, sink: S) -> Self {
        Self {
            runner,
            sink,
            metadata_policy: Box::new(NoopMetadataPolicy),
        }
    }

    /// Install a [`MetadataPolicy`] observing every command before it runs.
    /// Default is [`NoopMetadataPolicy`].
    pub fn with_metadata_policy(mut self, policy: Box<dyn MetadataPolicy>) -> Self {
        self.metadata_policy = policy;
        self
    }

    /// Consume the executor and return the underlying runner.
    ///
    /// Useful in tests to inspect what the runner recorded after execution.
    pub fn into_runner(self) -> R {
        self.runner
    }
}

impl<R: CommandRunner, S: OutputSink> Execute for Executor<R, S> {
    fn execute(&self, program: &Program) -> Result<Option<PipeValue>, ExecutionError> {
        let mut last_output: Option<PipeValue> = None;
        let mut last_success = true;
        let mut skip_reason: Option<&Op> = None;

        for pipeline in &program.pipelines {
            // Apply &&/|| gate from the previous pipeline's operator.
            if let Some(op) = skip_reason {
                let skip = match op {
                    Op::And => !last_success, // && skips on failure
                    Op::Or => last_success,   // || skips on success
                    _ => false,
                };
                if skip {
                    skip_reason = pipeline.operator.as_ref();
                    continue;
                }
            }

            let (output, success) = run_pipeline(
                &self.runner,
                &self.sink,
                &*self.metadata_policy,
                &pipeline.commands,
                last_output.take(),
            )?;
            last_output = output;
            last_success = success;
            skip_reason = pipeline.operator.as_ref();
        }

        Ok(last_output)
    }
}

// ============================================================================
// PRIVATE ORCHESTRATION HELPERS
// ============================================================================

/// Execute one pipeline, returning its final output and success flag.
///
/// `initial_input` is passed to the first command. The executor uses it to forward
/// output across a conditional `&&` or `||` boundary when the next pipeline runs.
fn run_pipeline<R: CommandRunner, S: OutputSink>(
    runner: &R,
    sink: &S,
    policy: &dyn MetadataPolicy,
    commands: &[Command],
    initial_input: Option<PipeValue>,
) -> Result<(Option<PipeValue>, bool), ExecutionError> {
    let mut pipe_input: Option<PipeValue> = initial_input;
    let mut context = ExecutionContext::new();
    let mut in_optional_chain = false;
    let mut pipeline_success = true;
    let mut saw_non_optional = false;

    for cmd in commands {
        policy.on_command(cmd);
        if cmd.optional {
            // Optional commands run independently (no piped input) and
            // contribute their string output to the accumulating Context.
            // Their success flag never fails the pipeline.
            in_optional_chain = true;
            let result = runner.run(cmd, None)?;
            let stdout_str = result.stdout.and_then(|b| String::from_utf8(b).ok());
            match stdout_str {
                Some(s) => context.set(&cmd.name, Value::String(s)),
                None => context.unset(&cmd.name),
            }
        } else {
            // Non-optional command: determine what input it receives.
            let input = if in_optional_chain {
                // Close the optional chain and pass accumulated Context as JSON.
                in_optional_chain = false;
                let json = {
                    let mut ctx = ExecutionContext::new();
                    std::mem::swap(&mut ctx, &mut context);
                    serde_json::to_string(&ctx).unwrap_or_else(|_| "{}".to_string())
                };
                Some(PipeValue::Bytes(json.into_bytes()))
            } else {
                pipe_input.take()
            };

            let result = runner.run(cmd, input.as_ref())?;
            saw_non_optional = true;
            pipeline_success = pipeline_success && result.success;

            // Handle output redirection (closes the pipeline for further `|`).
            if let Some(redirect) = &cmd.redirect {
                if let Some(stdout) = result.stdout {
                    match redirect {
                        Redirection::Truncate(path) => {
                            let resolved = runner.resolve_redirect(path);
                            sink.write_truncate(&resolved, &stdout)?
                        }
                        Redirection::Append(path) => {
                            let resolved = runner.resolve_redirect(path);
                            sink.write_append(&resolved, &stdout)?
                        }
                    }
                }
                pipe_input = None;
            } else {
                // Build the pipe value for the next command.
                // If this command is connected via |& the stderr is merged in.
                pipe_input = match &cmd.pipe {
                    Some(Op::PipeErr) => {
                        let mut combined = result.stdout.unwrap_or_default();
                        combined.extend(result.stderr.unwrap_or_default());
                        if combined.is_empty() {
                            None
                        } else {
                            Some(PipeValue::Bytes(combined))
                        }
                    }
                    _ => result.stdout.map(PipeValue::Bytes),
                };
            }
        }
    }

    let success = !saw_non_optional || pipeline_success;
    let output = if in_optional_chain {
        Some(PipeValue::Context(context))
    } else {
        pipe_input
    };
    Ok((output, success))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use slash_lang::parser::ast::Command;
    use slash_lang::parser::parse;

    use super::*;

    /// Test double: captures redirect writes in memory instead of hitting the FS.
    struct SpySink {
        truncates: RefCell<Vec<(String, Vec<u8>)>>,
        appends: RefCell<Vec<(String, Vec<u8>)>>,
    }

    impl SpySink {
        fn new() -> Self {
            Self {
                truncates: RefCell::new(vec![]),
                appends: RefCell::new(vec![]),
            }
        }
    }

    impl OutputSink for SpySink {
        fn write_truncate(&self, path: &str, data: &[u8]) -> Result<(), ExecutionError> {
            self.truncates
                .borrow_mut()
                .push((path.to_owned(), data.to_vec()));
            Ok(())
        }

        fn write_append(&self, path: &str, data: &[u8]) -> Result<(), ExecutionError> {
            self.appends
                .borrow_mut()
                .push((path.to_owned(), data.to_vec()));
            Ok(())
        }
    }

    /// Minimal runner that echoes its primary arg as stdout bytes.
    struct EchoRunner;

    impl CommandRunner for EchoRunner {
        fn run(
            &self,
            cmd: &Command,
            _input: Option<&PipeValue>,
        ) -> Result<CommandOutput, ExecutionError> {
            let out = cmd
                .primary
                .as_ref()
                .map(|segs| {
                    segs.iter()
                        .filter_map(|s| {
                            if let slash_lang::parser::segment::Segment::Literal(l) = s {
                                Some(l.as_str())
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            Ok(CommandOutput::with_stdout(format!("{out}\n").into_bytes()))
        }
    }

    #[test]
    fn redirect_truncate_uses_sink() {
        let sink = SpySink::new();
        let ex = Executor::with_sink(EchoRunner, sink);
        let prog = parse("/echo(hello) > /tmp/out.txt").unwrap();
        ex.execute(&prog).unwrap();

        let written = ex.sink.truncates.borrow();
        assert_eq!(written.len(), 1);
        assert_eq!(written[0].0, "/tmp/out.txt");
        assert_eq!(written[0].1, b"hello\n");
    }

    #[test]
    fn output_exit_code_defaults() {
        assert_eq!(CommandOutput::with_stdout(vec![1]).exit_code, None);
        assert_eq!(CommandOutput::ok().exit_code, Some(0));
        let out = CommandOutput::exited(Some(b"x".to_vec()), None, 3);
        assert_eq!(out.exit_code, Some(3));
        assert!(!out.success);
    }

    #[test]
    fn redirect_append_uses_sink() {
        let sink = SpySink::new();
        let ex = Executor::with_sink(EchoRunner, sink);
        let prog = parse("/echo(world) >> /tmp/out.txt").unwrap();
        ex.execute(&prog).unwrap();

        let written = ex.sink.appends.borrow();
        assert_eq!(written.len(), 1);
        assert_eq!(written[0].0, "/tmp/out.txt");
        assert_eq!(written[0].1, b"world\n");
    }
}
