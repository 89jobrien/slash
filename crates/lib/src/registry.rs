//! Dispatches parsed commands to registered handlers after resolving arguments.

use std::collections::HashMap;

use slash_lang::parser::ast::Command;

use slash_lang::parser::normalize::normalize_name;

use crate::builtins;
use crate::command::{ArgResolver, Cardinality, SlashCommand, SlenvArgResolver};
use crate::env::SlenvLoader;
use crate::executor::{CommandOutput, CommandRunner, ExecutionError, PipeValue};

/// A table of [`SlashCommand`] implementations dispatched by name.
///
/// Generic over [`ArgResolver`] so env-resolution behaviour is pluggable.
/// The default resolver is [`SlenvArgResolver`], which loads `.slenv`/`.env`.
/// Tests can inject [`NoopArgResolver`](crate::command::NoopArgResolver) to
/// bypass file I/O entirely.
///
/// Implements [`CommandRunner`] so it plugs directly into the existing
/// [`Executor`](crate::executor::Executor) orchestration engine.
///
/// # Examples
///
/// ```
/// use slash_lib::env::SlenvLoader;
/// use slash_lib::executor::{Execute, Executor, PipeValue};
/// use slash_lib::parser::parse;
/// use slash_lib::registry::CommandRegistry;
///
/// fn main() -> Result<(), slash_lib::parser::errors::ParseError> {
///     let registry = CommandRegistry::new(SlenvLoader::empty());
///     let executor = Executor::new(registry);
///     let program = parse("/echo(hello)")?;
///
///     let output = executor.execute(&program);
///     assert!(matches!(
///         output,
///         Ok(Some(PipeValue::Bytes(bytes))) if bytes.as_slice() == b"hello\n"
///     ));
///     Ok(())
/// }
/// ```
/// Errors from registering a command with [`CommandRegistry::register`].
#[derive(Debug, thiserror::Error)]
pub enum RegistrationError {
    /// A command with the same normalized name is already registered.
    #[error("duplicate command registration: /{name}")]
    DuplicateCommand { name: String },
}

pub struct CommandRegistry<A: ArgResolver = SlenvArgResolver> {
    commands: HashMap<String, Box<dyn SlashCommand>>,
    resolver: A,
}

impl CommandRegistry<SlenvArgResolver> {
    /// Create a registry with all builtins and env resolution from `dir/.slenv`.
    pub fn new(env: SlenvLoader) -> Self {
        let mut commands = HashMap::new();
        for cmd in builtins::all() {
            commands.insert(cmd.name().to_string(), cmd);
        }
        Self {
            commands,
            resolver: SlenvArgResolver(env),
        }
    }
}

impl<A: ArgResolver> CommandRegistry<A> {
    /// Create a registry with a custom arg resolver.
    pub fn with_resolver(resolver: A) -> Self {
        let mut commands = HashMap::new();
        for cmd in builtins::all() {
            commands.insert(cmd.name().to_string(), cmd);
        }
        Self { commands, resolver }
    }

    /// Register a custom command.
    ///
    /// The lookup key is the normalized command name; registering a second
    /// command whose name normalizes to an existing key is an error.
    pub fn register(&mut self, cmd: Box<dyn SlashCommand>) -> Result<(), RegistrationError> {
        let key = normalize_name(cmd.name());
        if self.commands.contains_key(&key) {
            return Err(RegistrationError::DuplicateCommand { name: key });
        }
        self.commands.insert(key, cmd);
        Ok(())
    }

    /// Iterate over registered commands in unspecified order.
    pub fn iter(&self) -> impl Iterator<Item = &dyn SlashCommand> {
        self.commands.values().map(Box::as_ref)
    }

    // TODO(config-driven-commands): load external command definitions and method schemas from config.
}

impl<A: ArgResolver> CommandRunner for CommandRegistry<A> {
    fn run(
        &self,
        cmd: &Command,
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        let handler =
            self.commands
                .get(&cmd.name)
                .ok_or_else(|| ExecutionError::UnknownCommand {
                    command: cmd.name.clone(),
                })?;

        // Resolve $KEY in primary arg.
        let primary = cmd.primary.as_ref().map(|p| self.resolver.resolve(p));

        // Resolve $KEY in all arg values.
        let resolved_args: Vec<slash_lang::parser::ast::Arg> = cmd
            .args
            .iter()
            .map(|a| slash_lang::parser::ast::Arg {
                name: a.name.clone(),
                value: a.value.as_ref().map(|v| {
                    vec![slash_lang::parser::segment::Segment::Literal(
                        self.resolver.resolve(v),
                    )]
                }),
            })
            .collect();

        // Validate methods against the command's declared MethodDefs:
        // known name, value presence matches takes_value, cardinality.
        let valid_methods = handler.methods();
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for arg in &resolved_args {
            let Some(def) = valid_methods.iter().find(|m| m.name == arg.name) else {
                return Err(ExecutionError::InvalidMethod {
                    command: cmd.name.clone(),
                    method: arg.name.clone(),
                    valid_methods: valid_methods.iter().map(|m| m.name.to_string()).collect(),
                });
            };
            if def.takes_value && arg.value.is_none() {
                return Err(ExecutionError::CommandFailed {
                    command: cmd.name.clone(),
                    message: format!("method '.{}' requires a value", arg.name),
                });
            }
            if !def.takes_value && arg.value.is_some() {
                return Err(ExecutionError::CommandFailed {
                    command: cmd.name.clone(),
                    message: format!("method '.{}' takes no value", arg.name),
                });
            }
            let count = seen.entry(arg.name.as_str()).or_insert(0);
            *count += 1;
            if def.cardinality == Cardinality::Once && *count > 1 {
                return Err(ExecutionError::CommandFailed {
                    command: cmd.name.clone(),
                    message: format!("method '.{}' may be given at most once", arg.name),
                });
            }
        }

        handler.execute(primary.as_deref(), &resolved_args, input)
    }

    fn resolve_redirect(&self, target: &str) -> String {
        match slash_lang::parser::segment::segment(target) {
            Ok(segs) => self.resolver.resolve(&segs),
            Err(_) => target.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::MethodDef;
    use crate::executor::{Execute, Executor};
    use slash_lang::parser::parse;

    fn registry() -> CommandRegistry {
        CommandRegistry::new(SlenvLoader::empty())
    }

    #[test]
    fn registry_lists_builtin_commands() {
        let reg = registry();
        let mut commands: Vec<_> = reg.iter().collect();
        commands.sort_unstable_by_key(|command| command.name());

        let names: Vec<_> = commands.iter().map(|command| command.name()).collect();
        let mut expected = vec!["echo", "find", "read", "write"];
        #[cfg(feature = "exec")]
        expected.push("exec");
        #[cfg(feature = "obfsck")]
        expected.push("obfsck");
        expected.sort_unstable();
        assert_eq!(names, expected);

        let echo = commands
            .iter()
            .find(|command| command.name() == "echo")
            .unwrap();
        assert_eq!(echo.methods(), [MethodDef::with_value("text").repeated()]);
    }

    #[test]
    fn echo_primary_arg() {
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse("/echo(hello world)").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap(), "hello world\n"),
            _ => panic!("expected bytes"),
        }
    }

    #[test]
    fn echo_text_method() {
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse("/echo.text(hello)").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap(), "hello\n"),
            _ => panic!("expected bytes"),
        }
    }

    #[test]
    fn read_file() {
        // Use file() to get path relative to workspace root.
        let manifest = env!("CARGO_MANIFEST_DIR");
        let path = format!("{}/Cargo.toml", manifest);
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse(&format!("/read({})", path)).unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => {
                let s = String::from_utf8(b).unwrap();
                assert!(s.contains("[package]"));
            }
            _ => panic!("expected bytes"),
        }
    }

    #[test]
    fn read_missing_file_fails() {
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse("/read(nonexistent_file_xyz.txt)").unwrap();
        assert!(ex.execute(&prog).is_err());
    }

    #[test]
    fn pipe_read_to_write_roundtrip() {
        let tmp = std::env::temp_dir().join("slash_test_write.txt");
        let tmp_path = tmp.display().to_string();
        let reg = registry();
        let ex = Executor::new(reg);

        // Write some content via echo | write
        let prog = parse(&format!("/echo(test content) | /write({})", tmp_path)).unwrap();
        ex.execute(&prog).unwrap();

        let content = std::fs::read_to_string(&tmp).unwrap();
        assert_eq!(content, "test content\n");
        let _ = std::fs::remove_file(&tmp);
    }

    #[cfg(feature = "exec")]
    #[test]
    fn exec_runs_command() {
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse("/exec(echo hello)").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap().trim(), "hello"),
            _ => panic!("expected bytes"),
        }
    }

    #[cfg(feature = "exec")]
    #[test]
    fn exec_failure_propagates() {
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse("/exec(false) && /echo(should not run)").unwrap();
        let result = ex.execute(&prog).unwrap();
        // /echo should not have run — result is None or empty
        assert!(result.is_none());
    }

    #[test]
    fn unknown_method_errors() {
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse("/echo.nonexistent(val)").unwrap();
        let err = match ex.execute(&prog) {
            Err(e) => e,
            Ok(_) => panic!("expected error for unknown method"),
        };
        let msg = err.to_string();
        assert!(msg.contains("unknown method '.nonexistent'"), "got: {msg}");
        assert!(
            msg.contains("text"),
            "should list valid methods, got: {msg}"
        );
    }

    #[test]
    fn unknown_command_errors() {
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse("/nonexistent").unwrap();
        assert!(ex.execute(&prog).is_err());
    }

    #[test]
    fn env_resolution_in_args() {
        let mut env = SlenvLoader::empty();
        env.insert_mut("MSG", "resolved");
        let reg = CommandRegistry::new(env);
        let ex = Executor::new(reg);
        let prog = parse("/echo($MSG)").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap(), "resolved\n"),
            _ => panic!("expected bytes"),
        }
    }

    #[test]
    fn find_glob() {
        // Use a relative path from the crate directory.
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse("/find(src/*.rs)").unwrap();

        // Run from the crate's own directory.
        let manifest = env!("CARGO_MANIFEST_DIR");
        std::env::set_current_dir(manifest).unwrap();

        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => {
                let s = String::from_utf8(b).unwrap();
                assert!(s.contains("lib.rs"));
            }
            _ => panic!("expected bytes"),
        }
    }

    #[test]
    fn echo_passes_through_piped_bytes() {
        let ex = Executor::new(registry());
        let result = ex.execute(&parse("/echo(data) | /echo").unwrap()).unwrap();

        assert!(matches!(result, Some(PipeValue::Bytes(bytes)) if bytes == b"data\n"));
    }

    #[test]
    fn write_append_preserves_existing_content() {
        let path = std::env::temp_dir().join(format!("slash-append-{}.txt", std::process::id()));
        let path = path.display().to_string();
        let ex = Executor::new(registry());

        ex.execute(&parse(&format!("/echo(first) | /write({path})")).unwrap())
            .unwrap();
        ex.execute(&parse(&format!("/echo(second) | /write({path}).append")).unwrap())
            .unwrap();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "first\nsecond\n");
        std::fs::remove_file(path).unwrap();
    }

    #[cfg(feature = "exec")]
    #[test]
    fn exec_receives_piped_stdin() {
        let ex = Executor::new(registry());
        let result = ex
            .execute(&parse("/echo(piped) | /exec(cat)").unwrap())
            .unwrap();

        assert!(matches!(result, Some(PipeValue::Bytes(bytes)) if bytes == b"piped\n"));
    }

    #[cfg(feature = "obfsck")]
    #[test]
    fn obfsck_accepts_primary_and_piped_input() {
        let ex = Executor::new(registry());

        let primary = ex.execute(&parse("/obfsck(plain text)").unwrap()).unwrap();
        assert!(matches!(primary, Some(PipeValue::Bytes(bytes)) if bytes == b"plain text"));

        let piped = ex
            .execute(&parse("/echo(plain text) | /obfsck.level(paranoid)").unwrap())
            .unwrap();
        assert!(matches!(piped, Some(PipeValue::Bytes(bytes)) if !bytes.is_empty()));
    }

    fn exec_err(src: &str) -> ExecutionError {
        let ex = Executor::new(registry());
        match ex.execute(&parse(src).unwrap()) {
            Err(e) => e,
            Ok(_) => panic!("expected execution error for {src}"),
        }
    }

    #[test]
    fn flag_method_rejects_value() {
        let err = exec_err("/write(output.txt).append(x)");
        assert!(matches!(
            err,
            ExecutionError::CommandFailed { ref command, .. } if command == "write"
        ));
    }

    #[test]
    fn value_method_requires_value() {
        let err = exec_err("/echo.text");
        assert!(matches!(err, ExecutionError::CommandFailed { .. }));
    }

    #[test]
    fn duplicate_once_method_rejected() {
        let err = exec_err("/write(output.txt).append.append");
        assert!(matches!(err, ExecutionError::CommandFailed { .. }));
    }

    #[test]
    fn echo_repeated_text_methods() {
        let reg = registry();
        let ex = Executor::new(reg);
        let prog = parse("/echo.text(a).text(b)").unwrap();
        let result = ex.execute(&prog).unwrap();
        match result {
            Some(PipeValue::Bytes(b)) => assert_eq!(String::from_utf8(b).unwrap(), "a b\n"),
            _ => panic!("expected bytes"),
        }
    }

    #[test]
    fn redirect_var_boundary_preserved() {
        let mut env = SlenvLoader::empty();
        let prefix = std::env::temp_dir().join(format!("slash-redir-{}/out-", std::process::id()));
        std::fs::create_dir_all(prefix.parent().unwrap()).unwrap();
        env.insert_mut("D", prefix.to_string_lossy().to_string());
        let reg = CommandRegistry::new(env);
        let ex = Executor::new(reg);
        ex.execute(&parse("/echo(hi) > ${D}suffix").unwrap())
            .unwrap();
        let path = format!("{}suffix", prefix.display());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "hi\n");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn duplicate_registration_rejected() {
        let mut reg = registry();
        let err = reg.register(Box::new(crate::builtins::Echo));
        assert!(matches!(
            err,
            Err(RegistrationError::DuplicateCommand { ref name }) if name == "echo"
        ));
    }

    #[cfg(feature = "obfsck")]
    #[test]
    fn obfsck_rejects_unknown_level() {
        let ex = Executor::new(registry());
        let result = ex.execute(&parse("/obfsck(text).level(unknown)").unwrap());

        assert!(
            matches!(result, Err(ExecutionError::CommandFailed { ref message, .. }) if message.contains("unknown level"))
        );
    }
}
