//! Interactive REPL for Slash.

use slash_lib::command::{PrevOutputResolver, SlenvArgResolver};
use slash_lib::config::{self, LoadedCommands};
use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, Executor, PipeValue, WorkflowRunner};
use slash_lib::parser::parse;
use slash_lib::registry::CommandRegistry;

/// Runs the interactive REPL loop until Ctrl-D or `exit`/`quit`.
pub fn run() {
    let executor = build_executor();
    let mut editor = build_editor();

    while let Some(line) = read_line(&mut editor) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if is_exit_command(trimmed) {
            break;
        }
        if trimmed == "help" || trimmed == "/help" {
            print!("{}", help_text());
            continue;
        }
        if trimmed == "/list" {
            print!("{}", format_commands(&executor));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("/ast ") {
            match format_ast(rest) {
                Ok(json) => println!("{json}"),
                Err(e) => eprintln!("{e}"),
            }
            continue;
        }
        execute_line(trimmed, &executor);
    }
}

type ReplRunner = WorkflowRunner<CommandRegistry<PrevOutputResolver<SlenvArgResolver>>>;

/// Builds the REPL's executor, registering any `primitive` commands and named
/// `workflow`s discovered via `SLASH_CONFIG` or an ancestor `slash.toml`.
fn build_executor() -> Executor<ReplRunner> {
    let cwd = std::env::current_dir().unwrap_or_default();
    let resolver = PrevOutputResolver::new(SlenvArgResolver(SlenvLoader::new(&cwd)));
    let mut registry = CommandRegistry::with_resolver(resolver);

    let loaded = load_commands_from_env(&cwd);
    for primitive in loaded.primitives {
        registry.register(Box::new(primitive));
    }

    Executor::new(WorkflowRunner::new(registry, loaded.workflows))
}

/// Resolves `SLASH_CONFIG`, falling back to discovering `slash.toml` upward
/// from `cwd`. Returns empty `LoadedCommands` when no config file is found;
/// prints a warning and returns empty `LoadedCommands` when a config file is
/// found but fails to load, so a bad config never prevents the REPL from starting.
fn load_commands_from_env(cwd: &std::path::Path) -> LoadedCommands {
    let override_path = std::env::var("SLASH_CONFIG")
        .ok()
        .map(std::path::PathBuf::from);
    let empty = || LoadedCommands {
        workflows: std::collections::HashMap::new(),
        primitives: Vec::new(),
    };

    let Some(path) = config::resolve_config_path(cwd, override_path.as_deref()) else {
        return empty();
    };

    match config::load_config(&path).and_then(config::build) {
        Ok(loaded) => loaded,
        Err(e) => {
            eprintln!("config error ({}): {e}", path.display());
            empty()
        }
    }
}

fn build_editor() -> reedline::Reedline {
    let history_path = std::env::var("SLASH_HISTORY")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| default_history_path());
    let history = reedline::FileBackedHistory::with_file(1000, history_path)
        .expect("failed to open slash history file");
    reedline::Reedline::create().with_history(Box::new(history))
}

fn default_history_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    std::path::PathBuf::from(home)
        .join(".config")
        .join("slash")
        .join("history.txt")
}

fn read_line(editor: &mut reedline::Reedline) -> Option<String> {
    let prompt = reedline::DefaultPrompt::default();
    match editor.read_line(&prompt) {
        Ok(reedline::Signal::Success(buffer)) => Some(buffer),
        Ok(reedline::Signal::CtrlC) => Some(String::new()),
        Ok(reedline::Signal::CtrlD) => None,
        Ok(_) => None,
        Err(_) => None,
    }
}

fn is_exit_command(trimmed: &str) -> bool {
    matches!(trimmed, "exit" | "quit" | "/exit" | "/quit")
}

fn help_text() -> &'static str {
    "slash REPL\n\
     \n\
     Commands:\n\
     /help              show this message\n\
     exit, quit (or /exit, /quit)   leave the REPL\n\
     \n\
     /list              show registered commands and builder methods\n\
     /ast <program>     print the parsed AST as JSON without executing\n\
     \n\
     Previous output:\n\
     $^                 references the last command's output\n\
     \n\
     Config (SLASH_CONFIG or an ancestor slash.toml):\n\
     named workflows and primitive commands appear in /list once loaded\n"
}

fn format_commands<A>(
    executor: &Executor<WorkflowRunner<CommandRegistry<PrevOutputResolver<A>>>>,
) -> String
where
    A: slash_lib::command::ArgResolver,
{
    let mut commands: Vec<_> = executor.registry().inner().iter().collect();
    commands.sort_unstable_by(|left, right| left.name().cmp(right.name()));

    let mut out = String::new();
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
            out.push_str(&format!("/{}\n", command.name()));
        } else {
            out.push_str(&format!("/{} {methods}\n", command.name()));
        }
    }
    out
}

fn format_ast(input: &str) -> Result<String, String> {
    let program = parse(input).map_err(|e| format!("parse error: {e}"))?;
    serde_json::to_string_pretty(&program).map_err(|e| format!("serialization error: {e}"))
}

fn execute_line<A>(
    input: &str,
    executor: &Executor<WorkflowRunner<CommandRegistry<PrevOutputResolver<A>>>>,
) where
    A: slash_lib::command::ArgResolver,
{
    match parse(input) {
        Ok(program) => match executor.execute(&program) {
            Ok(Some(PipeValue::Bytes(b))) => {
                let text = String::from_utf8_lossy(&b).to_string();
                print!("{text}");
                executor
                    .registry()
                    .inner()
                    .resolver()
                    .set_last_output(Some(text));
            }
            Ok(Some(PipeValue::Context(ctx))) => {
                let json = ctx.to_json();
                println!("{json}");
                executor
                    .registry()
                    .inner()
                    .resolver()
                    .set_last_output(Some(json));
            }
            Ok(None) => {
                executor.registry().inner().resolver().set_last_output(None);
            }
            Err(e) => eprintln!("error: {e:?}"),
        },
        Err(e) => eprintln!("parse error: {e}"),
    }
}

/// Runs a single line against `executor` and returns its printable output,
/// without touching stdin/stdout. Used for testing the execution path in
/// isolation from the interactive reedline loop.
#[doc(hidden)]
pub fn run_line_for_test<A>(
    input: &str,
    executor: &Executor<WorkflowRunner<CommandRegistry<PrevOutputResolver<A>>>>,
) -> Option<String>
where
    A: slash_lib::command::ArgResolver,
{
    let program = parse(input).ok()?;
    match executor.execute(&program).ok()? {
        Some(PipeValue::Bytes(b)) => Some(String::from_utf8_lossy(&b).to_string()),
        Some(PipeValue::Context(ctx)) => Some(ctx.to_json()),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slash_lib::command::NoopArgResolver;

    fn test_executor(
    ) -> Executor<WorkflowRunner<CommandRegistry<PrevOutputResolver<NoopArgResolver>>>> {
        let resolver = PrevOutputResolver::new(NoopArgResolver);
        let registry = CommandRegistry::with_resolver(resolver);
        Executor::new(WorkflowRunner::new(
            registry,
            std::collections::HashMap::new(),
        ))
    }

    #[test]
    fn is_exit_command_accepts_bare_and_slash_forms() {
        assert!(is_exit_command("exit"));
        assert!(is_exit_command("quit"));
        assert!(is_exit_command("/exit"));
        assert!(is_exit_command("/quit"));
        assert!(!is_exit_command("/echo"));
    }

    #[test]
    fn help_text_lists_exit_quit_and_prev_output() {
        let text = help_text();
        assert!(text.contains("exit"));
        assert!(text.contains("quit"));
        assert!(text.contains("$^"));
        assert!(text.contains("/help"));
        assert!(text.contains("/list"));
        assert!(text.contains("/ast"));
    }

    #[test]
    fn format_commands_lists_builtins_sorted_with_methods() {
        let executor = test_executor();
        let listing = format_commands(&executor);
        assert!(listing.contains("/echo"));
        assert!(listing.contains("/read"));
        let echo_line = listing.lines().position(|l| l.starts_with("/echo"));
        let read_line = listing.lines().position(|l| l.starts_with("/read"));
        assert!(echo_line < read_line);
    }

    #[test]
    fn format_ast_returns_pretty_json_for_valid_program() {
        let json = format_ast("/echo(hello)").expect("parse should succeed");
        assert!(json.contains("\"echo\""));
    }

    #[test]
    fn format_ast_returns_error_for_invalid_program() {
        let result = format_ast("/echo(unclosed");
        assert!(result.is_err());
        assert!(result.unwrap_err().starts_with("parse error:"));
    }

    #[test]
    fn run_line_executes_and_returns_output() {
        let executor = test_executor();
        let output = run_line_for_test("/echo(hi)", &executor);
        assert_eq!(output, Some("hi\n".to_string()));
    }

    #[test]
    fn run_line_returns_none_on_parse_error() {
        let executor = test_executor();
        let output = run_line_for_test("/echo(unclosed", &executor);
        assert_eq!(output, None);
    }

    #[test]
    fn config_driven_workflow_runs_via_slash_config_env() {
        let dir =
            std::env::temp_dir().join(format!("slash-repl-config-driven-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let config_path = dir.join("slash.toml");
        std::fs::write(
            &config_path,
            r#"
                [[command]]
                kind = "workflow"
                name = "greet"
                program = "/echo(hi)"
            "#,
        )
        .unwrap();

        // SAFETY: nextest runs each test in its own process, so this does not
        // race with other tests' environment reads/writes.
        unsafe {
            std::env::set_var("SLASH_CONFIG", &config_path);
        }
        let executor = build_executor();
        let output = run_line_for_test("/greet", &executor);
        unsafe {
            std::env::remove_var("SLASH_CONFIG");
        }

        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(output, Some("hi\n".to_string()));
    }
}
