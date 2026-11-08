//! Interactive REPL for Slash.

use slash_lib::command::{PrevOutputResolver, SlenvArgResolver};
use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, Executor, PipeValue};
use slash_lib::parser::parse;
use slash_lib::registry::CommandRegistry;

/// Runs the interactive REPL loop until Ctrl-D or `exit`/`quit`.
pub fn run() {
    let resolver = PrevOutputResolver::new(SlenvArgResolver(SlenvLoader::new(
        &std::env::current_dir().unwrap_or_default(),
    )));
    let registry = CommandRegistry::with_resolver(resolver);
    let executor = Executor::new(registry);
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
        execute_line(trimmed, &executor);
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
     Previous output:\n\
     $^                 references the last command's output\n\
     \n\
     Use /list from the slash-cmd binary (slash --list) to see registered commands.\n"
}

fn execute_line<A>(input: &str, executor: &Executor<CommandRegistry<PrevOutputResolver<A>>>)
where
    A: slash_lib::command::ArgResolver,
{
    match parse(input) {
        Ok(program) => match executor.execute(&program) {
            Ok(Some(PipeValue::Bytes(b))) => {
                let text = String::from_utf8_lossy(&b).to_string();
                print!("{text}");
                executor.registry().resolver().set_last_output(Some(text));
            }
            Ok(Some(PipeValue::Context(ctx))) => {
                let json = ctx.to_json();
                println!("{json}");
                executor.registry().resolver().set_last_output(Some(json));
            }
            Ok(None) => {
                executor.registry().resolver().set_last_output(None);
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
    executor: &Executor<CommandRegistry<PrevOutputResolver<A>>>,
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
    }

    #[test]
    fn run_line_executes_and_returns_output() {
        let resolver = PrevOutputResolver::new(NoopArgResolver);
        let registry = CommandRegistry::with_resolver(resolver);
        let executor = Executor::new(registry);
        let output = run_line_for_test("/echo(hi)", &executor);
        assert_eq!(output, Some("hi\n".to_string()));
    }

    #[test]
    fn run_line_returns_none_on_parse_error() {
        let resolver = PrevOutputResolver::new(NoopArgResolver);
        let registry = CommandRegistry::with_resolver(resolver);
        let executor = Executor::new(registry);
        let output = run_line_for_test("/echo(unclosed", &executor);
        assert_eq!(output, None);
    }
}
