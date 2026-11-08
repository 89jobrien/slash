//! A `SlashCommand` adapter registered from a config `primitive` entry.

use slash_lang::parser::ast::Arg;

use crate::command::{MethodDef, SlashCommand};
use crate::executor::{CommandOutput, ExecutionError, PipeValue};

use super::MethodDefToml;

/// A command registered from a config `primitive` entry.
///
/// Its method schema is honored (the registry validates `.method()` calls against
/// it exactly as it would for a builtin), but execution is not yet implemented —
/// declarative execution semantics are deferred to a follow-up design.
pub struct ConfiguredPrimitive {
    name: String,
    method_defs: Vec<MethodDef>,
}

impl ConfiguredPrimitive {
    /// Builds a primitive command from its config name and TOML method definitions.
    ///
    /// `MethodDef::name` is `&'static str`; since `methods` comes from runtime config,
    /// each name is leaked once here. This is a one-time, bounded leak at config-load
    /// time (one allocation per configured method, for the process lifetime), not a
    /// per-call cost.
    pub fn new(name: String, methods: Vec<MethodDefToml>) -> Self {
        let method_defs = methods
            .into_iter()
            .map(|m| {
                let leaked_name: &'static str = Box::leak(m.name.into_boxed_str());
                if m.takes_value {
                    MethodDef::with_value(leaked_name)
                } else {
                    MethodDef::flag(leaked_name)
                }
            })
            .collect();
        Self { name, method_defs }
    }
}

impl SlashCommand for ConfiguredPrimitive {
    fn name(&self) -> &str {
        &self.name
    }

    fn methods(&self) -> &[MethodDef] {
        &self.method_defs
    }

    fn execute(
        &self,
        _primary: Option<&str>,
        _args: &[Arg],
        _input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        Err(ExecutionError::Runner(format!(
            "primitive command '{}' is not yet implemented",
            self.name
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_and_methods_reflect_config() {
        let primitive = ConfiguredPrimitive::new(
            "lint-staged".to_string(),
            vec![
                MethodDefToml {
                    name: "level".to_string(),
                    takes_value: true,
                },
                MethodDefToml {
                    name: "fix".to_string(),
                    takes_value: false,
                },
            ],
        );

        assert_eq!(primitive.name(), "lint-staged");
        let methods = primitive.methods();
        assert_eq!(methods.len(), 2);
        assert_eq!(methods[0].name, "level");
        assert!(methods[0].takes_value);
        assert_eq!(methods[1].name, "fix");
        assert!(!methods[1].takes_value);
    }

    #[test]
    fn execute_returns_not_yet_implemented_error() {
        let primitive = ConfiguredPrimitive::new("lint-staged".to_string(), vec![]);
        let result = primitive.execute(None, &[], None);
        match result {
            Err(ExecutionError::Runner(msg)) => {
                assert!(msg.contains("lint-staged"));
                assert!(msg.contains("not yet implemented"));
            }
            other => panic!("expected a runner error, got Ok={}", other.is_ok()),
        }
    }
}
