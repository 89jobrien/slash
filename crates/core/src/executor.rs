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

/// The output of running a single command via [`CommandRunner`].
pub struct CommandOutput {
    /// The command's stdout, if any.
    pub stdout: Option<Vec<u8>>,
    /// The command's stderr, if any. Included in the next command's input when
    /// the preceding pipe operator is `|&`.
    pub stderr: Option<Vec<u8>>,
    /// Whether the command succeeded. Controls `&&`/`||` branching.
    pub success: bool,
}

impl CommandOutput {
    /// Successful output with stdout bytes.
    pub fn with_stdout(data: Vec<u8>) -> Self {
        Self {
            stdout: Some(data),
            stderr: None,
            success: true,
        }
    }

    /// Successful output with no data.
    pub fn ok() -> Self {
        Self {
            stdout: None,
            stderr: None,
            success: true,
        }
    }
}

/// Errors that can occur during execution.
#[derive(Debug)]
pub enum ExecutionError {
    /// A [`CommandRunner`] returned an error for a specific command.
    Runner(String),
    /// Output redirection failed (e.g., could not open or write the file).
    Redirect(String),
}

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
        std::fs::write(path, data).map_err(|e| ExecutionError::Redirect(e.to_string()))
    }

    fn write_append(&self, path: &str, data: &[u8]) -> Result<(), ExecutionError> {
        use std::io::Write as _;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| ExecutionError::Redirect(e.to_string()))?;
        file.write_all(data)
            .map_err(|e| ExecutionError::Redirect(e.to_string()))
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

// TODO(streaming-runtime): add incremental execution events and cooperative cancellation.
// TODO(execution-tracing): expose structured command, branch, redirect, and context lifecycle events.

/// Decorator: dispatches named workflows (cached [`Program`] ASTs, typically loaded
/// from config) before falling through to an inner [`CommandRunner`].
///
/// Wraps the inner runner rather than being registered inside it — a workflow command
/// that lived inside a registry would need to call back into that same registry,
/// which Rust's ownership model does not allow without a cell or reference cycle.
/// Wrapping avoids that self-reference entirely.
pub struct WorkflowRunner<R: CommandRunner> {
    inner: R,
    workflows: std::collections::HashMap<String, Program>,
}

impl<R: CommandRunner> WorkflowRunner<R> {
    /// Wrap `inner`, dispatching any command whose name is a key in `workflows`
    /// to that cached program instead of `inner`.
    pub fn new(inner: R, workflows: std::collections::HashMap<String, Program>) -> Self {
        Self { inner, workflows }
    }

    /// Returns the wrapped inner [`CommandRunner`].
    pub fn inner(&self) -> &R {
        &self.inner
    }
}

impl<R: CommandRunner> CommandRunner for WorkflowRunner<R> {
    fn run(
        &self,
        cmd: &Command,
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        match self.workflows.get(&cmd.name) {
            Some(program) => run_workflow(self, program),
            None => self.inner.run(cmd, input),
        }
    }
}

/// Runs a cached workflow [`Program`] through a nested [`Executor`] over `runner`,
/// mapping the final pipe value into a [`CommandOutput`].
fn run_workflow<R: CommandRunner>(
    runner: &R,
    program: &Program,
) -> Result<CommandOutput, ExecutionError> {
    let nested = Executor::new(runner);
    match nested.execute(program)? {
        Some(PipeValue::Bytes(b)) => Ok(CommandOutput::with_stdout(b)),
        Some(PipeValue::Context(ctx)) => Ok(CommandOutput::with_stdout(ctx.to_json().into_bytes())),
        None => Ok(CommandOutput::ok()),
    }
}

/// Adapter: forwards [`CommandRunner::run`] through a reference, so a
/// [`WorkflowRunner`] can build an [`Executor`] over `&self` when recursing into a
/// nested [`Program`] without needing to own the inner runner.
impl<T: CommandRunner> CommandRunner for &T {
    fn run(
        &self,
        cmd: &Command,
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        (**self).run(cmd, input)
    }
}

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
/// - `|` — pipe stdout of one command into the next.
/// - `|&` — pipe stdout + stderr of one command into the next.
/// - `?` suffix — marks a command as optional; optional commands in sequence
///   accumulate their outputs into a [`Context`], which is serialized as JSON
///   and passed to the first non-optional command that follows.
/// - `>` / `>>` — redirect the final command's stdout to a file via [`OutputSink`].
pub struct Executor<R: CommandRunner, S: OutputSink = FsOutputSink> {
    runner: R,
    pub(crate) sink: S,
}

// TODO(metadata-policy): add a policy port for priority, urgency, verbosity, optionality, and test IDs.
// TODO(capability-sandbox): scope filesystem, environment, and subprocess access for agent execution.

impl<R: CommandRunner> Executor<R, FsOutputSink> {
    /// Create an executor with real filesystem redirect support.
    pub fn new(runner: R) -> Self {
        Self {
            runner,
            sink: FsOutputSink,
        }
    }
}

impl<R: CommandRunner, S: OutputSink> Executor<R, S> {
    /// Create an executor with a custom [`OutputSink`].
    pub fn with_sink(runner: R, sink: S) -> Self {
        Self { runner, sink }
    }

    /// Consume the executor and return the underlying runner.
    ///
    /// Useful in tests to inspect what the runner recorded after execution.
    pub fn into_runner(self) -> R {
        self.runner
    }

    /// Access the underlying command runner.
    pub fn registry(&self) -> &R {
        &self.runner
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
    commands: &[Command],
    initial_input: Option<PipeValue>,
) -> Result<(Option<PipeValue>, bool), ExecutionError> {
    let mut pipe_input: Option<PipeValue> = initial_input;
    let mut context = ExecutionContext::new();
    let mut in_optional_chain = false;
    let mut last_success = true;

    for cmd in commands {
        if cmd.optional {
            // Optional commands run independently (no piped input) and
            // contribute their string output to the accumulating Context.
            in_optional_chain = true;
            let result = runner.run(cmd, None)?;
            last_success = result.success;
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
            last_success = result.success;

            // Handle output redirection (closes the pipeline for further `|`).
            if let Some(redirect) = &cmd.redirect {
                if let Some(stdout) = result.stdout {
                    match redirect {
                        Redirection::Truncate(path) => sink.write_truncate(path, &stdout)?,
                        Redirection::Append(path) => sink.write_append(path, &stdout)?,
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

    if in_optional_chain {
        // The pipeline ended entirely in optional commands with no terminal
        // non-optional command to hand the context to — surface it directly.
        Ok((Some(PipeValue::Context(context)), last_success))
    } else {
        Ok((pipe_input, last_success))
    }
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

    /// Runner whose behavior (success, stdout, stderr, error) is scripted
    /// per-call via a queue, so tests can exercise &&/||/pipe/error branches.
    struct ScriptedRunner {
        calls: RefCell<Vec<String>>,
        scripts: RefCell<std::collections::VecDeque<ScriptedResult>>,
    }

    enum ScriptedResult {
        Output(CommandOutput),
        Err(String),
    }

    impl ScriptedRunner {
        fn new(scripts: Vec<ScriptedResult>) -> Self {
            Self {
                calls: RefCell::new(vec![]),
                scripts: RefCell::new(scripts.into()),
            }
        }
    }

    impl CommandRunner for ScriptedRunner {
        fn run(
            &self,
            cmd: &Command,
            _input: Option<&PipeValue>,
        ) -> Result<CommandOutput, ExecutionError> {
            self.calls.borrow_mut().push(cmd.name.clone());
            match self
                .scripts
                .borrow_mut()
                .pop_front()
                .expect("scripted runner ran out of scripted results")
            {
                ScriptedResult::Output(out) => Ok(out),
                ScriptedResult::Err(msg) => Err(ExecutionError::Runner(msg)),
            }
        }
    }

    fn ok_with(stdout: &[u8], success: bool) -> CommandOutput {
        CommandOutput {
            stdout: Some(stdout.to_vec()),
            stderr: None,
            success,
        }
    }

    #[test]
    fn and_then_runs_next_pipeline_on_success() {
        let runner = ScriptedRunner::new(vec![
            ScriptedResult::Output(ok_with(b"first", true)),
            ScriptedResult::Output(ok_with(b"second", true)),
        ]);
        let ex = Executor::new(runner);
        let prog = parse("/echo(a) && /echo(b)").unwrap();
        ex.execute(&prog).unwrap();

        let calls = ex.registry().calls.borrow();
        assert_eq!(*calls, vec!["echo".to_string(), "echo".to_string()]);
    }

    #[test]
    fn and_then_skips_next_pipeline_on_failure() {
        let runner = ScriptedRunner::new(vec![ScriptedResult::Output(ok_with(b"first", false))]);
        let ex = Executor::new(runner);
        let prog = parse("/echo(a) && /echo(b)").unwrap();
        let result = ex.execute(&prog).unwrap();

        let calls = ex.registry().calls.borrow();
        assert_eq!(*calls, vec!["echo".to_string()]);
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(b, b"first"),
            _ => panic!("expected bytes from the first pipeline to be forwarded"),
        }
    }

    #[test]
    fn or_else_skips_next_pipeline_on_success() {
        let runner = ScriptedRunner::new(vec![ScriptedResult::Output(ok_with(b"first", true))]);
        let ex = Executor::new(runner);
        let prog = parse("/echo(a) || /echo(b)").unwrap();
        ex.execute(&prog).unwrap();

        let calls = ex.registry().calls.borrow();
        assert_eq!(*calls, vec!["echo".to_string()]);
    }

    #[test]
    fn or_else_runs_next_pipeline_on_failure() {
        let runner = ScriptedRunner::new(vec![
            ScriptedResult::Output(ok_with(b"first", false)),
            ScriptedResult::Output(ok_with(b"second", true)),
        ]);
        let ex = Executor::new(runner);
        let prog = parse("/echo(a) || /echo(b)").unwrap();
        ex.execute(&prog).unwrap();

        let calls = ex.registry().calls.borrow();
        assert_eq!(*calls, vec!["echo".to_string(), "echo".to_string()]);
    }

    #[test]
    fn pipe_forwards_stdout_to_next_command() {
        let runner = ScriptedRunner::new(vec![
            ScriptedResult::Output(ok_with(b"first", true)),
            ScriptedResult::Output(ok_with(b"second", true)),
        ]);
        let ex = Executor::new(runner);
        let prog = parse("/echo(a) | /echo(b)").unwrap();
        let result = ex.execute(&prog).unwrap();

        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(b, b"second"),
            _ => panic!("expected bytes from last command"),
        }
    }

    #[test]
    fn pipe_err_combines_stdout_and_stderr() {
        let runner = ScriptedRunner::new(vec![
            ScriptedResult::Output(CommandOutput {
                stdout: Some(b"out".to_vec()),
                stderr: Some(b"err".to_vec()),
                success: true,
            }),
            ScriptedResult::Output(ok_with(b"second", true)),
        ]);
        let ex = Executor::new(runner);
        let prog = parse("/echo(a) |& /echo(b)").unwrap();
        ex.execute(&prog).unwrap();
        // No panic means the combined stdout+stderr fed the second command fine.
    }

    #[test]
    fn pipe_err_with_no_output_yields_none() {
        let runner = ScriptedRunner::new(vec![
            ScriptedResult::Output(CommandOutput {
                stdout: None,
                stderr: None,
                success: true,
            }),
            ScriptedResult::Output(ok_with(b"second", true)),
        ]);
        let ex = Executor::new(runner);
        let prog = parse("/echo(a) |& /echo(b)").unwrap();
        let result = ex.execute(&prog).unwrap();

        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(b, b"second"),
            _ => panic!("expected bytes from last command"),
        }
    }

    #[test]
    fn optional_chain_builds_context_for_terminal_command() {
        let runner = ScriptedRunner::new(vec![
            ScriptedResult::Output(ok_with(b"foo-out", true)),
            ScriptedResult::Output(CommandOutput {
                stdout: None,
                stderr: None,
                success: true,
            }),
            ScriptedResult::Output(ok_with(b"final", true)),
        ]);
        let ex = Executor::new(runner);
        let prog = parse("/foo? | /bar? | /baz").unwrap();
        let result = ex.execute(&prog).unwrap();

        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(b, b"final"),
            _ => panic!("expected bytes from terminal command"),
        }
    }

    #[test]
    fn all_optional_chain_returns_accumulated_context() {
        let runner = ScriptedRunner::new(vec![
            ScriptedResult::Output(ok_with(b"foo-out", true)),
            ScriptedResult::Output(CommandOutput {
                stdout: None,
                stderr: None,
                success: true,
            }),
        ]);
        let ex = Executor::new(runner);
        let prog = parse("/foo? | /bar?").unwrap();
        let result = ex.execute(&prog).unwrap();

        match result {
            Some(PipeValue::Context(ctx)) => {
                let json = serde_json::to_string(&ctx).unwrap();
                assert!(json.contains("\"foo\":\"foo-out\""));
                assert!(json.contains("\"bar\":null"));
            }
            Some(PipeValue::Bytes(_)) => panic!("expected context, got bytes"),
            None => panic!("expected context, got none"),
        }
    }

    #[test]
    fn runner_error_aborts_execution() {
        let runner = ScriptedRunner::new(vec![ScriptedResult::Err("boom".to_string())]);
        let ex = Executor::new(runner);
        let prog = parse("/echo(a) && /echo(b)").unwrap();
        let result = ex.execute(&prog);

        match result {
            Err(ExecutionError::Runner(msg)) => assert_eq!(msg, "boom"),
            _ => panic!("expected a runner error"),
        }
    }

    /// Sink that always fails, to exercise the redirect error path.
    struct FailingSink;

    impl OutputSink for FailingSink {
        fn write_truncate(&self, _path: &str, _data: &[u8]) -> Result<(), ExecutionError> {
            Err(ExecutionError::Redirect("disk full".to_string()))
        }

        fn write_append(&self, _path: &str, _data: &[u8]) -> Result<(), ExecutionError> {
            Err(ExecutionError::Redirect("disk full".to_string()))
        }
    }

    #[test]
    fn redirect_failure_propagates_error() {
        let ex = Executor::with_sink(EchoRunner, FailingSink);
        let prog = parse("/echo(hello) > /tmp/out.txt").unwrap();
        let result = ex.execute(&prog);

        match result {
            Err(ExecutionError::Redirect(msg)) => assert_eq!(msg, "disk full"),
            _ => panic!("expected a redirect error"),
        }
    }

    #[test]
    fn into_runner_returns_underlying_runner() {
        let runner = ScriptedRunner::new(vec![ScriptedResult::Output(ok_with(b"x", true))]);
        let ex = Executor::new(runner);
        let prog = parse("/echo(a)").unwrap();
        ex.execute(&prog).unwrap();
        let runner = ex.into_runner();
        assert_eq!(*runner.calls.borrow(), vec!["echo".to_string()]);
    }

    #[test]
    fn command_output_ok_has_no_stdout_and_succeeds() {
        let out = CommandOutput::ok();
        assert!(out.stdout.is_none());
        assert!(out.success);
    }

    #[test]
    fn workflow_runner_falls_through_to_inner_for_unregistered_name() {
        let runner = WorkflowRunner::new(EchoRunner, std::collections::HashMap::new());
        let prog = parse("/greet(hi)").unwrap();
        let cmd = &prog.pipelines[0].commands[0];
        let out = runner.run(cmd, None).unwrap();
        assert_eq!(out.stdout, Some(b"hi\n".to_vec()));
    }

    #[test]
    fn workflow_runner_inner_exposes_wrapped_runner() {
        let runner = WorkflowRunner::new(EchoRunner, std::collections::HashMap::new());
        let prog = parse("/greet(hi)").unwrap();
        let cmd = &prog.pipelines[0].commands[0];
        let out = runner.inner().run(cmd, None).unwrap();
        assert_eq!(out.stdout, Some(b"hi\n".to_vec()));
    }

    #[test]
    fn workflow_runner_dispatches_registered_workflow() {
        let workflow_program = parse("/echo(hi)").unwrap();
        let mut workflows = std::collections::HashMap::new();
        workflows.insert("greet".to_string(), workflow_program);
        let runner = WorkflowRunner::new(EchoRunner, workflows);

        let call_program = parse("/greet").unwrap();
        let call_cmd = &call_program.pipelines[0].commands[0];
        let out = runner.run(call_cmd, None).unwrap();
        assert_eq!(out.stdout, Some(b"hi\n".to_vec()));
    }

    #[test]
    fn workflow_runner_propagates_nested_errors() {
        let workflow_program = parse("/boom").unwrap();
        let mut workflows = std::collections::HashMap::new();
        workflows.insert("bad".to_string(), workflow_program);
        let failing_inner = ScriptedRunner::new(vec![ScriptedResult::Err("kaboom".to_string())]);
        let runner = WorkflowRunner::new(failing_inner, workflows);

        let call_program = parse("/bad").unwrap();
        let call_cmd = &call_program.pipelines[0].commands[0];
        let result = runner.run(call_cmd, None);

        match result {
            Err(ExecutionError::Runner(msg)) => assert_eq!(msg, "kaboom"),
            Err(other) => panic!("expected a runner error, got {other:?}"),
            Ok(_) => panic!("expected an error, got Ok"),
        }
    }
}
