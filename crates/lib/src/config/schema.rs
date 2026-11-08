//! Deserializable schema for `slash.toml` config files.

use serde::Deserialize;

/// Top-level `slash.toml` shape: an array of command definitions.
#[derive(Debug, Clone, Deserialize)]
pub struct CommandConfig {
    /// Each `[[command]]` table in the config file.
    #[serde(default)]
    pub command: Vec<ConfigEntry>,
}

/// One `[[command]]` entry — either a named workflow or a primitive command schema.
#[derive(Debug, Clone, Deserialize)]
pub struct ConfigEntry {
    /// Which kind of command this entry defines.
    pub kind: EntryKind,
    /// The name the command is registered under (e.g. `/name`).
    pub name: String,
    /// The Slash program this workflow expands to. Required when `kind` is `Workflow`.
    pub program: Option<String>,
    /// The builder-chain methods this primitive accepts. Required when `kind` is `Primitive`.
    pub methods: Option<Vec<MethodDefToml>>,
}

/// Which kind of command a [`ConfigEntry`] defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    /// A fixed pipeline of existing commands, parsed once and run by name.
    Workflow,
    /// A new command schema whose execution is not yet implemented.
    Primitive,
}

/// TOML representation of [`slash_core::command::MethodDef`], whose `name` field is
/// `&'static str` and so cannot be deserialized directly from config-sourced data.
#[derive(Debug, Clone, Deserialize)]
pub struct MethodDefToml {
    /// The method name (e.g. `"text"`, `"level"`).
    pub name: String,
    /// Whether this method requires a value: `.method(value)` vs `.flag`.
    pub takes_value: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_workflow_and_primitive_entries() {
        let toml_str = r#"
            [[command]]
            kind = "workflow"
            name = "deploy"
            program = "/read(config.yml) | /exec(./deploy.sh)"

            [[command]]
            kind = "primitive"
            name = "lint-staged"
            methods = [
              { name = "level", takes_value = true },
              { name = "fix", takes_value = false },
            ]
        "#;

        let config: CommandConfig = toml::from_str(toml_str).expect("should deserialize");
        assert_eq!(config.command.len(), 2);

        let workflow = &config.command[0];
        assert_eq!(workflow.kind, EntryKind::Workflow);
        assert_eq!(workflow.name, "deploy");
        assert_eq!(
            workflow.program.as_deref(),
            Some("/read(config.yml) | /exec(./deploy.sh)")
        );

        let primitive = &config.command[1];
        assert_eq!(primitive.kind, EntryKind::Primitive);
        assert_eq!(primitive.name, "lint-staged");
        let methods = primitive.methods.as_ref().expect("methods should be set");
        assert_eq!(methods.len(), 2);
        assert_eq!(methods[0].name, "level");
        assert!(methods[0].takes_value);
        assert_eq!(methods[1].name, "fix");
        assert!(!methods[1].takes_value);
    }
}
