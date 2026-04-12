use std::cell::RefCell;
use std::collections::HashMap;

use slash_lang::parser::ast::Command;

use crate::executor::{CommandOutput, CommandRunner, ExecutionError, PipeValue};

/// Handler function signature for registered commands.
///
/// Receives the full [`Command`] (name, args, priority, urgency, verbosity)
/// and optional piped input. Returns the command's output or a hard error.
type Handler = Box<dyn Fn(&Command, Option<&PipeValue>) -> Result<CommandOutput, ExecutionError>>;

/// A table of named command handlers that implements [`CommandRunner`].
///
/// Commands are registered by name. When the executor dispatches a command,
/// the registry looks up the normalized name and calls the corresponding
/// handler. Unknown commands produce a hard [`ExecutionError`].
///
/// Uses interior mutability so that builtins like `/def` can register new
/// handlers at runtime through `&self`.
pub struct CommandRegistry {
    handlers: RefCell<HashMap<String, Handler>>,
}

impl CommandRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            handlers: RefCell::new(HashMap::new()),
        };
        registry.register_builtins();
        registry
    }

    /// Register a named command handler.
    pub fn register(
        &mut self,
        name: impl Into<String>,
        handler: impl Fn(&Command, Option<&PipeValue>) -> Result<CommandOutput, ExecutionError> + 'static,
    ) {
        self.handlers.borrow_mut().insert(name.into(), Box::new(handler));
    }

    /// Register a handler through a shared reference (for runtime registration).
    pub fn register_runtime(
        &self,
        name: impl Into<String>,
        handler: impl Fn(&Command, Option<&PipeValue>) -> Result<CommandOutput, ExecutionError> + 'static,
    ) {
        self.handlers.borrow_mut().insert(name.into(), Box::new(handler));
    }

    fn register_builtins(&mut self) {
        self.register("echo", builtin_echo);
    }
}

impl Default for CommandRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandRunner for CommandRegistry {
    fn run(&self, cmd: &Command, input: Option<&PipeValue>) -> Result<CommandOutput, ExecutionError> {
        let handlers = self.handlers.borrow();
        let handler = handlers
            .get(&cmd.name)
            .ok_or_else(|| ExecutionError::Runner(format!("unknown command: /{}", cmd.name)))?;
        handler(cmd, input)
    }
}

// ============================================================================
// BUILTINS
// ============================================================================

/// `/echo` — writes all arg values to stdout, separated by spaces.
///
/// If piped input is present and no args are given, passes input through.
fn builtin_echo(cmd: &Command, input: Option<&PipeValue>) -> Result<CommandOutput, ExecutionError> {
    let output = if cmd.args.is_empty() {
        match input {
            Some(PipeValue::Bytes(b)) => Some(b.clone()),
            Some(PipeValue::Context(ctx)) => Some(ctx.to_json().into_bytes()),
            None => None,
        }
    } else {
        let parts: Vec<&str> = cmd
            .args
            .iter()
            .map(|a| a.value.as_deref().unwrap_or(&a.name))
            .collect();
        let mut out = parts.join(" ");
        out.push('\n');
        Some(out.into_bytes())
    };

    Ok(CommandOutput { stdout: output, stderr: None, success: true })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::{Execute, Executor};
    use slash_lang::parser::parse;

    #[test]
    fn echo_with_args() {
        let registry = CommandRegistry::new();
        let ex = Executor::new(registry);
        let prog = parse("/echo.hello.world").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap(), "hello world\n"),
            _ => panic!("expected bytes output"),
        }
    }

    #[test]
    fn echo_passes_through_piped_input() {
        let mut registry = CommandRegistry::new();
        registry.register("source", |_, _| {
            Ok(CommandOutput {
                stdout: Some(b"piped data".to_vec()),
                stderr: None,
                success: true,
            })
        });
        let ex = Executor::new(registry);
        let prog = parse("/source | /echo").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap(), "piped data"),
            _ => panic!("expected bytes output"),
        }
    }

    #[test]
    fn echo_with_key_value_args() {
        let registry = CommandRegistry::new();
        let ex = Executor::new(registry);
        let prog = parse("/echo.msg(hello)").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap(), "hello\n"),
            _ => panic!("expected bytes output"),
        }
    }

    #[test]
    fn unknown_command_is_hard_error() {
        let registry = CommandRegistry::new();
        let ex = Executor::new(registry);
        let prog = parse("/nonexistent").unwrap();
        let result = ex.execute(&prog);
        assert!(result.is_err());
    }

    #[test]
    fn runtime_registration() {
        let registry = CommandRegistry::new();
        registry.register_runtime("greet", |_, _| {
            Ok(CommandOutput {
                stdout: Some(b"hi\n".to_vec()),
                stderr: None,
                success: true,
            })
        });
        let ex = Executor::new(registry);
        let prog = parse("/greet").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap(), "hi\n"),
            _ => panic!("expected bytes output"),
        }
    }

    #[test]
    fn registered_commands_work_in_pipelines() {
        let mut registry = CommandRegistry::new();
        registry.register("upper", |_, input| {
            let out = match input {
                Some(PipeValue::Bytes(b)) => {
                    String::from_utf8_lossy(b).to_uppercase().into_bytes()
                }
                _ => vec![],
            };
            Ok(CommandOutput { stdout: Some(out), stderr: None, success: true })
        });
        let ex = Executor::new(registry);
        let prog = parse("/echo.hello | /upper").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap(), "HELLO\n"),
            _ => panic!("expected bytes output"),
        }
    }
}
