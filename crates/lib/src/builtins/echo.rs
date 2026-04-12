use slash_lang::parser::ast::Arg;

use crate::command::SlashCommand;
use crate::executor::{CommandOutput, ExecutionError, PipeValue};

/// `/echo` — produce text output.
///
/// `/echo(hello world)` — primary arg as output.
/// `/echo.text(hello world)` — `.text()` method as output.
/// `/echo` (with piped input) — pass-through.
pub struct Echo;

impl SlashCommand for Echo {
    fn name(&self) -> &str {
        "echo"
    }

    fn execute(
        &self,
        primary: Option<&str>,
        args: &[Arg],
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        // Primary arg takes precedence.
        if let Some(text) = primary {
            let mut out = text.to_string();
            out.push('\n');
            return Ok(CommandOutput { stdout: Some(out.into_bytes()), stderr: None, success: true });
        }

        // Collect all .text() values.
        let texts: Vec<&str> = args
            .iter()
            .filter(|a| a.name == "text")
            .filter_map(|a| a.value.as_deref())
            .collect();

        if !texts.is_empty() {
            let mut out = texts.join(" ");
            out.push('\n');
            return Ok(CommandOutput { stdout: Some(out.into_bytes()), stderr: None, success: true });
        }

        // Bare flag args as words (backwards compat with existing tests).
        let words: Vec<&str> = args
            .iter()
            .map(|a| a.value.as_deref().unwrap_or(&a.name))
            .collect();

        if !words.is_empty() {
            let mut out = words.join(" ");
            out.push('\n');
            return Ok(CommandOutput { stdout: Some(out.into_bytes()), stderr: None, success: true });
        }

        // Pass-through piped input.
        let output = match input {
            Some(PipeValue::Bytes(b)) => Some(b.clone()),
            Some(PipeValue::Context(ctx)) => Some(ctx.to_json().into_bytes()),
            None => None,
        };

        Ok(CommandOutput { stdout: output, stderr: None, success: true })
    }
}
