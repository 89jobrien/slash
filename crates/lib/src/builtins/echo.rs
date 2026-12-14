//! Provides `/echo` text output and piped-input pass-through.

use slash_lang::parser::ast::Arg;

use crate::command::{MethodDef, SlashCommand};
use crate::executor::{CommandOutput, ExecutionError, PipeValue};

/// Typed methods for `/echo`. Adding a variant here forces exhaustive handling in `execute`.
enum EchoMethod {
    Text(Option<String>),
}

impl TryFrom<&Arg> for EchoMethod {
    type Error = ExecutionError;
    fn try_from(arg: &Arg) -> Result<Self, Self::Error> {
        match arg.name.as_str() {
            "text" => Ok(Self::Text(arg.value_str())),
            other => Err(ExecutionError::CommandFailed {
                command: "echo".to_string(),
                message: format!("unknown method '.{other}'"),
            }),
        }
    }
}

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

    fn methods(&self) -> &[MethodDef] {
        static METHODS: [MethodDef; 1] = [MethodDef::with_value("text").repeated()];
        &METHODS
    }

    fn execute(
        &self,
        primary: Option<&str>,
        args: &[Arg],
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        let methods: Vec<EchoMethod> = args
            .iter()
            .map(EchoMethod::try_from)
            .collect::<Result<_, _>>()?;

        // Primary arg takes precedence.
        if let Some(text) = primary {
            let mut out = text.to_string();
            out.push('\n');
            return Ok(CommandOutput::with_stdout(out.into_bytes()));
        }

        // Collect all .text() values.
        let texts: Vec<String> = methods
            .into_iter()
            .filter_map(|m| match m {
                EchoMethod::Text(v) => v,
            })
            .collect();

        if !texts.is_empty() {
            let mut out = texts.join(" ");
            out.push('\n');
            return Ok(CommandOutput::with_stdout(out.into_bytes()));
        }

        // Pass-through piped input.
        match input {
            Some(PipeValue::Bytes(b)) => Ok(CommandOutput::with_stdout(b.clone())),
            Some(PipeValue::Context(ctx)) => {
                Ok(CommandOutput::with_stdout(ctx.to_json().into_bytes()))
            }
            None => Ok(CommandOutput::ok()),
        }
    }
}
