use slash_lang::parser::ast::Arg;

use crate::executor::{CommandOutput, ExecutionError, PipeValue};

/// Port: a self-contained tool that knows its own methods.
///
/// Each implementor is a builtin command (e.g. `/read`, `/exec`, `/find`).
/// The command validates its own arguments and methods internally.
/// The registry holds these as `Box<dyn SlashCommand>` and dispatches by name.
pub trait SlashCommand: Send + Sync {
    /// The command's registered name (e.g. `"read"`, `"exec"`).
    fn name(&self) -> &str;

    /// Execute the command.
    ///
    /// - `primary` — the value from `/cmd(value)` syntax, if present.
    /// - `args` — builder-chain methods (e.g. `.find(old).replace(new)`).
    /// - `input` — piped data from the previous command, if any.
    fn execute(
        &self,
        primary: Option<&str>,
        args: &[Arg],
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError>;
}
