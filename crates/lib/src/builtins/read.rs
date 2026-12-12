//! Provides `/read` file-content output.

use slash_lang::parser::ast::Arg;

use crate::command::{MethodDef, SlashCommand};
use crate::executor::{CommandOutput, ExecutionError, PipeValue};

/// `/read(path)` — read a file's contents to stdout.
///
/// Pure `std::fs::read`. No shell, no subprocess.
pub struct Read;

impl SlashCommand for Read {
    fn name(&self) -> &str {
        "read"
    }

    fn methods(&self) -> &[MethodDef] {
        &[]
    }

    fn execute(
        &self,
        primary: Option<&str>,
        _args: &[Arg],
        _input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        let path = primary.ok_or_else(|| ExecutionError::CommandFailed {
            command: "read".to_string(),
            message: "requires a path: /read(file.txt)".to_string(),
        })?;

        let content = std::fs::read(path).map_err(|e| ExecutionError::CommandFailed {
            command: "read".to_string(),
            message: format!("{path}: {e}"),
        })?;

        Ok(CommandOutput::with_stdout(content))
    }
}
