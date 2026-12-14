//! Defines command metadata and ports for execution and argument resolution.

use slash_lang::parser::ast::Arg;
use slash_lang::parser::segment::Segment;

use crate::executor::{CommandOutput, ExecutionError, PipeValue};

/// How many times a builder-chain method may appear on one command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cardinality {
    /// The method may appear at most once.
    Once,
    /// The method may appear any number of times.
    Repeated,
}

/// Describes a single builder-chain method that a command accepts.
///
/// Used by the registry to validate `.method()` calls before dispatch.
#[derive(Debug, Clone, PartialEq)]
pub struct MethodDef {
    /// The method name (e.g. `"text"`, `"level"`, `"append"`).
    pub name: &'static str,
    /// Whether this method requires a value: `.method(value)` vs `.flag`.
    pub takes_value: bool,
    /// How many times the method may appear.
    pub cardinality: Cardinality,
}

impl MethodDef {
    /// Defines a flag that takes no value.
    pub const fn flag(name: &'static str) -> Self {
        Self {
            name,
            takes_value: false,
            cardinality: Cardinality::Once,
        }
    }

    /// Defines a method that requires an argument value.
    pub const fn with_value(name: &'static str) -> Self {
        Self {
            name,
            takes_value: true,
            cardinality: Cardinality::Once,
        }
    }

    /// Allow this method to appear repeatedly on one command.
    pub const fn repeated(mut self) -> Self {
        self.cardinality = Cardinality::Repeated;
        self
    }
}

/// Port: a self-contained tool that knows its own methods.
///
/// Each implementor is a builtin command (e.g. `/read`, `/exec`, `/find`).
/// The registry holds these as `Box<dyn SlashCommand>` and dispatches by name.
pub trait SlashCommand: Send + Sync {
    /// The command's registered name (e.g. `"read"`, `"exec"`).
    fn name(&self) -> &str;

    /// The methods this command accepts.
    ///
    /// The registry validates all `.method()` args against this list before
    /// calling [`execute`](Self::execute). Unknown methods are rejected with
    /// a clear error message.
    fn methods(&self) -> &[MethodDef];

    /// Execute the command.
    ///
    /// - `primary` — the value from `/cmd(value)` syntax, if present.
    /// - `args` — builder-chain methods, already validated against [`methods`](Self::methods).
    /// - `input` — piped data from the previous command, if any.
    ///
    /// # Errors
    ///
    /// Returns [`ExecutionError`] when the command cannot complete. The executor
    /// treats this as a hard failure and stops the current program.
    fn execute(
        &self,
        primary: Option<&str>,
        args: &[Arg],
        input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError>;
}

// ============================================================================
// ARG RESOLVER PORT
// ============================================================================

/// Port: resolves a sequence of pre-parsed [`Segment`]s into a single string.
///
/// The composition root wires in a concrete resolver. Callers such as the
/// command registry stay generic over this trait so environment-loading
/// behavior can be replaced without changing dispatch.
pub trait ArgResolver {
    /// Resolves parsed argument segments into a single string.
    fn resolve(&self, segments: &[Segment]) -> String;
}

/// Adapter: resolves segments via a [`SlenvLoader`](crate::env::SlenvLoader)
/// (`.slenv` → `.env` → dotenvx → process env).
pub struct SlenvArgResolver(pub crate::env::SlenvLoader);

impl ArgResolver for SlenvArgResolver {
    fn resolve(&self, segments: &[Segment]) -> String {
        self.0.resolve_segments(segments)
    }
}

/// Adapter: pass-through resolver that returns literals unchanged and leaves
/// `$VAR` references unexpanded. Used in tests and contexts where env
/// resolution is not desired.
pub struct NoopArgResolver;

impl ArgResolver for NoopArgResolver {
    fn resolve(&self, segments: &[Segment]) -> String {
        use slash_lang::parser::segment::Segment;
        segments
            .iter()
            .map(|s| match s {
                Segment::Literal(lit) => lit.as_str(),
                Segment::VarRef(key) => key.as_str(),
            })
            .collect()
    }
}
