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
            other => Err(ExecutionError::Runner(format!(
                "/write: unknown method '.{other}'"
            ))),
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

        let path = primary.ok_or_else(|| {
            ExecutionError::Runner("/write requires a path: /write(file.txt)".into())
        })?;

        let data = match input {
            Some(PipeValue::Bytes(b)) => b.as_slice(),
            Some(PipeValue::Context(ctx)) => {
                let json = ctx.to_json();
                return write_data(path, json.as_bytes(), &methods);
            }
            None => return Err(ExecutionError::Runner("/write: no piped input".into())),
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
    let map_err = |e: std::io::Error| ExecutionError::Runner(format!("/write({}): {}", path, e));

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::Context;
    use std::fs;

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("slash_write_test_{}_{}", std::process::id(), name))
    }

    #[test]
    fn missing_path_is_an_error() {
        let write = Write;
        let input = PipeValue::Bytes(b"data".to_vec());
        let result = write.execute(None, &[], Some(&input));
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("requires a path")),
            _ => panic!("expected runner error"),
        }
    }

    #[test]
    fn unknown_method_is_an_error() {
        let write = Write;
        let bad = Arg {
            name: "bogus".to_string(),
            value: None,
        };
        let input = PipeValue::Bytes(b"data".to_vec());
        let result = write.execute(Some("/tmp/whatever"), &[bad], Some(&input));
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("unknown method")),
            _ => panic!("expected runner error"),
        }
    }

    #[test]
    fn no_input_is_an_error() {
        let write = Write;
        let result = write.execute(Some("/tmp/whatever"), &[], None);
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("no piped input")),
            _ => panic!("expected runner error"),
        }
    }

    #[test]
    fn overwrites_file_with_bytes_input() {
        let write = Write;
        let path = temp_path("overwrite.txt");
        fs::write(&path, b"old").expect("setup write should succeed");
        let input = PipeValue::Bytes(b"new".to_vec());
        write
            .execute(Some(path.to_str().expect("utf8 path")), &[], Some(&input))
            .expect("write should succeed");
        let contents = fs::read_to_string(&path).expect("read back should succeed");
        assert_eq!(contents, "new");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn appends_when_append_flag_set() {
        let write = Write;
        let path = temp_path("append.txt");
        let _ = fs::remove_file(&path);
        fs::write(&path, b"first").expect("setup write should succeed");
        let append = Arg {
            name: "append".to_string(),
            value: None,
        };
        let input = PipeValue::Bytes(b"-second".to_vec());
        write
            .execute(
                Some(path.to_str().expect("utf8 path")),
                &[append],
                Some(&input),
            )
            .expect("write should succeed");
        let contents = fs::read_to_string(&path).expect("read back should succeed");
        assert_eq!(contents, "first-second");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn context_input_writes_serialized_json() {
        let write = Write;
        let path = temp_path("context.txt");
        let mut ctx = Context::new();
        ctx.set("key", "value".into());
        let input = PipeValue::Context(ctx);
        write
            .execute(Some(path.to_str().expect("utf8 path")), &[], Some(&input))
            .expect("write should succeed");
        let contents = fs::read_to_string(&path).expect("read back should succeed");
        assert!(contents.contains("\"key\":\"value\""));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn io_error_is_reported_for_unwritable_path() {
        let write = Write;
        let input = PipeValue::Bytes(b"data".to_vec());
        let result = write.execute(
            Some("/no/such/directory/at/all/file.txt"),
            &[],
            Some(&input),
        );
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("/write(")),
            _ => panic!("expected runner error"),
        }
    }
}
