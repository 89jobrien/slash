use std::collections::HashMap;

use slash_lang::parser::ast::Program;

/// Accumulated context passed through a pipe chain of optional commands.
/// Each key is the command name; `None` means the command produced no output.
pub struct Context {
    pub values: HashMap<String, Option<String>>,
}

impl Context {
    pub fn new() -> Self {
        Self {
            values: HashMap::new(),
        }
    }

    pub fn insert(&mut self, key: impl Into<String>, value: Option<String>) {
        self.values.insert(key.into(), value);
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

/// Value flowing through a pipe between commands.
pub enum PipeValue {
    /// Raw byte stream from a non-optional command (`/foo | /bar`).
    Bytes(Vec<u8>),
    /// Accumulated context from a chain of optional commands (`/foo? | /bar? | /baz`).
    /// The terminal non-optional command receives this as a JSON object.
    Context(Context),
}

#[derive(Debug)]
pub enum ExecutionError {
    NotImplemented,
}

pub trait Execute {
    fn execute(&self, program: &Program) -> Result<PipeValue, ExecutionError>;
}
