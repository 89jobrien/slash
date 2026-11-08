//! Loads named workflows and primitive-command schemas from a `slash.toml` config file.

mod error;
mod loader;
mod primitive;
mod schema;

pub use error::ConfigError;
pub use loader::{discover_config, load_config, resolve_config_path};
pub use primitive::ConfiguredPrimitive;
pub use schema::{CommandConfig, ConfigEntry, EntryKind, MethodDefToml};

/// Named workflows (cached ASTs) and primitive commands assembled from a
/// [`CommandConfig`], ready for composition-root wiring.
pub struct LoadedCommands {
    /// Workflow name -> cached program, ready for [`crate::executor::WorkflowRunner`].
    pub workflows: std::collections::HashMap<String, slash_lang::parser::ast::Program>,
    /// Primitive commands, ready to register into a [`crate::registry::CommandRegistry`].
    pub primitives: Vec<ConfiguredPrimitive>,
}

/// Validates and assembles a [`CommandConfig`] into [`LoadedCommands`].
///
/// Each `workflow` entry's `program` is parsed here (fail-fast, named in the error);
/// each `primitive` entry becomes a [`ConfiguredPrimitive`].
pub fn build(config: CommandConfig) -> Result<LoadedCommands, ConfigError> {
    let mut workflows = std::collections::HashMap::new();
    let mut primitives = Vec::new();

    for entry in config.command {
        match entry.kind {
            EntryKind::Workflow => {
                let program_str = entry.program.ok_or_else(|| ConfigError::InvalidEntry {
                    name: entry.name.clone(),
                    reason: "workflow entries require a `program` field".to_string(),
                })?;
                let program = slash_lang::parser::parse(&program_str).map_err(|source| {
                    ConfigError::ParseEntry {
                        name: entry.name.clone(),
                        source,
                    }
                })?;
                workflows.insert(entry.name, program);
            }
            EntryKind::Primitive => {
                let methods = entry.methods.ok_or_else(|| ConfigError::InvalidEntry {
                    name: entry.name.clone(),
                    reason: "primitive entries require a `methods` field".to_string(),
                })?;
                primitives.push(ConfiguredPrimitive::new(entry.name, methods));
            }
        }
    }

    Ok(LoadedCommands {
        workflows,
        primitives,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::SlashCommand;

    fn workflow_entry(name: &str, program: Option<&str>) -> ConfigEntry {
        ConfigEntry {
            kind: EntryKind::Workflow,
            name: name.to_string(),
            program: program.map(str::to_string),
            methods: None,
        }
    }

    fn primitive_entry(name: &str, methods: Option<Vec<MethodDefToml>>) -> ConfigEntry {
        ConfigEntry {
            kind: EntryKind::Primitive,
            name: name.to_string(),
            program: None,
            methods,
        }
    }

    #[test]
    fn builds_workflow_and_primitive_entries() {
        let config = CommandConfig {
            command: vec![
                workflow_entry("greet", Some("/echo(hi)")),
                primitive_entry(
                    "lint-staged",
                    Some(vec![MethodDefToml {
                        name: "fix".to_string(),
                        takes_value: false,
                    }]),
                ),
            ],
        };

        let loaded = build(config).expect("should build");
        assert_eq!(loaded.workflows.len(), 1);
        assert!(loaded.workflows.contains_key("greet"));
        let expected = slash_lang::parser::parse("/echo(hi)").unwrap();
        assert_eq!(loaded.workflows["greet"], expected);

        assert_eq!(loaded.primitives.len(), 1);
        assert_eq!(loaded.primitives[0].name(), "lint-staged");
    }

    #[test]
    fn workflow_entry_without_program_is_invalid() {
        let config = CommandConfig {
            command: vec![workflow_entry("greet", None)],
        };
        match build(config) {
            Err(ConfigError::InvalidEntry { name, .. }) => assert_eq!(name, "greet"),
            Err(other) => panic!("expected InvalidEntry, got {other:?}"),
            Ok(_) => panic!("expected an error, got Ok"),
        }
    }

    #[test]
    fn primitive_entry_without_methods_is_invalid() {
        let config = CommandConfig {
            command: vec![primitive_entry("lint-staged", None)],
        };
        match build(config) {
            Err(ConfigError::InvalidEntry { name, .. }) => assert_eq!(name, "lint-staged"),
            Err(other) => panic!("expected InvalidEntry, got {other:?}"),
            Ok(_) => panic!("expected an error, got Ok"),
        }
    }

    #[test]
    fn workflow_entry_with_invalid_program_is_parse_entry_error() {
        let config = CommandConfig {
            command: vec![workflow_entry("broken", Some("/echo(unclosed"))],
        };
        match build(config) {
            Err(ConfigError::ParseEntry { name, .. }) => assert_eq!(name, "broken"),
            Err(other) => panic!("expected ParseEntry, got {other:?}"),
            Ok(_) => panic!("expected an error, got Ok"),
        }
    }
}
