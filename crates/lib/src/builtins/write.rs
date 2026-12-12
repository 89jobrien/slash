//! Provides `/write` overwrite and append operations for piped input.

use slash_lang::parser::ast::Arg;

use crate::command::{MethodDef, SlashCommand};
use crate::executor::{CommandOutput, ExecutionError, PipeValue};

/// Typed methods for `/write`. Adding a variant here forces exhaustive handling in `execute`.
enum WriteMethod {
    Append,
}

impl TryFrom<&Arg> for WriteMethod {
    type Error = ExecutionError;
    fn try_from(arg: &Arg) -> Result<Self, Self::Error> {
        match arg.name.as_str() {
            "append" => Ok(Self::Append),
            other => Err(ExecutionError::CommandFailed {
                command: "write".to_string(),
                message: format!("unknown method '.{other}'"),
            }),
        }
    }
}

/// `/write(path)` — write piped input to a file.
///
/// Pure `std::fs::write`. Overwrites by default.
/// `/write(path).append` — append instead of overwrite.
pub struct Write;

impl SlashCommand for Write {
    fn name(&self) -> &str {
        "write"
    }

    fn methods(&self) -> &[MethodDef] {
        static METHODS: [MethodDef; 1] = [MethodDef::flag("append")];
        &METHODS
    }

    fn execute(
        &self,
        primary: Option<&str>,
        args: &[Arg],
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        let methods: Vec<WriteMethod> = args
            .iter()
            .map(WriteMethod::try_from)
            .collect::<Result<_, _>>()?;

        let path = primary.ok_or_else(|| ExecutionError::CommandFailed {
            command: "write".to_string(),
            message: "requires a path: /write(file.txt)".to_string(),
        })?;

        let data = match input {
            Some(PipeValue::Bytes(b)) => b.as_slice(),
            Some(PipeValue::Context(ctx)) => {
                let json = ctx.to_json();
                return write_data(path, json.as_bytes(), &methods);
            }
            None => {
                return Err(ExecutionError::CommandFailed {
                    command: "write".to_string(),
                    message: "no piped input".to_string(),
                })
            }
        };

        write_data(path, data, &methods)
    }
}

fn write_data(
    path: &str,
    data: &[u8],
    methods: &[WriteMethod],
) -> Result<CommandOutput, ExecutionError> {
    let append = methods.iter().any(|m| matches!(m, WriteMethod::Append));
    let map_err = |e: std::io::Error| ExecutionError::CommandFailed {
        command: "write".to_string(),
        message: format!("{path}: {e}"),
    };

    if append {
        use std::io::Write as _;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(&map_err)?;
        file.write_all(data).map_err(map_err)?;
    } else {
        std::fs::write(path, data).map_err(map_err)?;
    }

    Ok(CommandOutput::ok())
}
