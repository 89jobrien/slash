//! Loads named workflows and primitive-command schemas from a `slash.toml` config file.

mod error;
mod loader;
mod primitive;
mod schema;

pub use error::ConfigError;
pub use loader::{discover_config, load_config, resolve_config_path};
pub use primitive::ConfiguredPrimitive;
pub use schema::{CommandConfig, ConfigEntry, EntryKind, MethodDefToml};
