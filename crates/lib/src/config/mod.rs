//! Loads named workflows and primitive-command schemas from a `slash.toml` config file.

mod error;
mod schema;

pub use error::ConfigError;
pub use schema::{CommandConfig, ConfigEntry, EntryKind, MethodDefToml};
