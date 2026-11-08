//! Defines command metadata and ports for execution and argument resolution.

use slash_lang::parser::ast::Arg;
use slash_lang::parser::segment::Segment;

use crate::executor::{CommandOutput, ExecutionError, PipeValue};

/// Describes a single builder-chain method that a command accepts.
///
/// Used by the registry to validate `.method()` calls before dispatch.
#[derive(Debug, Clone, PartialEq)]
pub struct MethodDef {
    /// The method name (e.g. `"text"`, `"level"`, `"append"`).
    pub name: &'static str,
    /// Whether this method requires a value: `.method(value)` vs `.flag`.
    pub takes_value: bool,
}

impl MethodDef {
    /// Defines a flag that takes no value.
    pub const fn flag(name: &'static str) -> Self {
        Self {
            name,
            takes_value: false,
        }
    }

    /// Defines a method that requires an argument value.
    pub const fn with_value(name: &'static str) -> Self {
        Self {
            name,
            takes_value: true,
        }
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
                Segment::PrevOutput => "$^",
            })
            .collect()
    }
}

/// Adapter: resolves [`Segment::PrevOutput`] to the most recent command
/// output, delegating all other segments to an inner [`ArgResolver`].
pub struct PrevOutputResolver<A: ArgResolver> {
    inner: A,
    last_output: std::cell::RefCell<Option<String>>,
}

impl<A: ArgResolver> PrevOutputResolver<A> {
    /// Wrap `inner`, starting with no previous output.
    pub fn new(inner: A) -> Self {
        Self {
            inner,
            last_output: std::cell::RefCell::new(None),
        }
    }

    /// Replace the stored previous-output value (e.g. after each REPL line).
    pub fn set_last_output(&self, value: Option<String>) {
        *self.last_output.borrow_mut() = value;
    }
}

impl<A: ArgResolver> ArgResolver for PrevOutputResolver<A> {
    fn resolve(&self, segments: &[Segment]) -> String {
        let mut result = String::new();
        let mut run_start = 0;

        for (i, seg) in segments.iter().enumerate() {
            if matches!(seg, Segment::PrevOutput) {
                if i > run_start {
                    result.push_str(&self.inner.resolve(&segments[run_start..i]));
                }
                result.push_str(self.last_output.borrow().as_deref().unwrap_or(""));
                run_start = i + 1;
            }
        }

        if run_start < segments.len() {
            result.push_str(&self.inner.resolve(&segments[run_start..]));
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slash_lang::parser::segment::Segment;

    #[test]
    fn method_def_flag_takes_no_value() {
        let m = MethodDef::flag("append");
        assert_eq!(m.name, "append");
        assert!(!m.takes_value);
    }

    #[test]
    fn method_def_with_value_requires_value() {
        let m = MethodDef::with_value("text");
        assert_eq!(m.name, "text");
        assert!(m.takes_value);
    }

    #[test]
    fn slenv_arg_resolver_delegates_to_loader() {
        let mut loader = crate::env::SlenvLoader::empty();
        loader.insert_mut("NAME", "world");
        let resolver = SlenvArgResolver(loader);
        let result = resolver.resolve(&[
            Segment::Literal("hello ".to_string()),
            Segment::VarRef("NAME".to_string()),
        ]);
        assert_eq!(result, "hello world");
    }

    #[test]
    fn noop_resolver_renders_prev_output_as_literal_marker() {
        let resolver = NoopArgResolver;
        let result = resolver.resolve(&[Segment::PrevOutput]);
        assert_eq!(result, "$^");
    }

    #[test]
    fn prev_output_resolver_resolves_marker() {
        let resolver = PrevOutputResolver::new(NoopArgResolver);
        resolver.set_last_output(Some("hello".to_string()));
        let result = resolver.resolve(&[Segment::PrevOutput]);
        assert_eq!(result, "hello");
    }

    #[test]
    fn prev_output_resolver_empty_when_unset() {
        let resolver = PrevOutputResolver::new(NoopArgResolver);
        let result = resolver.resolve(&[Segment::PrevOutput]);
        assert_eq!(result, "");
    }

    #[test]
    fn prev_output_resolver_delegates_non_prev_segments() {
        let resolver = PrevOutputResolver::new(NoopArgResolver);
        let result = resolver.resolve(&[
            Segment::Literal("x=".to_string()),
            Segment::VarRef("FOO".to_string()),
        ]);
        assert_eq!(result, "x=FOO");
    }

    #[test]
    fn prev_output_resolver_mixes_prev_and_other_segments() {
        let resolver = PrevOutputResolver::new(NoopArgResolver);
        resolver.set_last_output(Some("prev".to_string()));
        let result = resolver.resolve(&[
            Segment::Literal("a=".to_string()),
            Segment::PrevOutput,
            Segment::Literal(" b=".to_string()),
            Segment::VarRef("FOO".to_string()),
        ]);
        assert_eq!(result, "a=prev b=FOO");
    }
}
