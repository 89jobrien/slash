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
        let path = primary.ok_or_else(|| {
            ExecutionError::Runner("/read requires a path: /read(file.txt)".into())
        })?;

        let content = std::fs::read(path)
            .map_err(|e| ExecutionError::Runner(format!("/read({}): {}", path, e)))?;

        Ok(CommandOutput::with_stdout(content))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_path_is_an_error() {
        let read = Read;
        let result = read.execute(None, &[], None);
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("requires a path")),
            _ => panic!("expected runner error"),
        }
    }

    #[test]
    fn missing_file_reports_runner_error() {
        let read = Read;
        let result = read.execute(Some("/no/such/file/at/all.txt"), &[], None);
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("/read(")),
            _ => panic!("expected runner error"),
        }
    }

    #[test]
    fn reads_file_contents_into_stdout() {
        let read = Read;
        let path = std::env::temp_dir().join(format!("slash_read_test_{}.txt", std::process::id()));
        std::fs::write(&path, b"hello world").expect("setup write should succeed");
        let out = read
            .execute(Some(path.to_str().expect("utf8 path")), &[], None)
            .expect("read should succeed");
        assert_eq!(out.stdout, Some(b"hello world".to_vec()));
        let _ = std::fs::remove_file(&path);
    }
}
