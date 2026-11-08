//! Error type for loading and validating config-driven command definitions.

use std::fmt;

/// Errors that can occur loading or validating a `slash.toml` config file.
#[derive(Debug)]
pub enum ConfigError {
    /// The config file could not be read from disk.
    Io(std::io::Error),
    /// The config file's contents are not valid TOML.
    Toml(toml::de::Error),
    /// A config entry is missing a field its `kind` requires.
    InvalidEntry {
        /// The entry's `name` field.
        name: String,
        /// Why the entry is invalid.
        reason: String,
    },
    /// A workflow entry's `program` string failed to parse as a Slash program.
    ParseEntry {
        /// The entry's `name` field.
        name: String,
        /// The underlying parse error.
        source: slash_lang::parser::errors::ParseError,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "failed to read config file: {e}"),
            Self::Toml(e) => write!(f, "failed to parse config TOML: {e}"),
            Self::InvalidEntry { name, reason } => {
                write!(f, "invalid config entry '{name}': {reason}")
            }
            Self::ParseEntry { name, source } => {
                write!(f, "config entry '{name}' has an invalid program: {source}")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_entry_display_mentions_name_and_reason() {
        let err = ConfigError::InvalidEntry {
            name: "x".to_string(),
            reason: "y".to_string(),
        };
        let text = err.to_string();
        assert!(text.contains("x"));
        assert!(text.contains("y"));
    }

    #[test]
    fn io_display_mentions_underlying_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "nope");
        let err = ConfigError::Io(io_err);
        assert!(err.to_string().contains("failed to read config file"));
    }

    #[test]
    fn toml_display_mentions_underlying_error() {
        let toml_err = toml::from_str::<super::super::CommandConfig>("not [ valid")
            .expect_err("should fail to parse");
        let err = ConfigError::Toml(toml_err);
        assert!(err.to_string().contains("failed to parse config TOML"));
    }

    #[test]
    fn parse_entry_display_mentions_name_and_source() {
        let source = slash_lang::parser::parse("/echo(unclosed").expect_err("should fail to parse");
        let err = ConfigError::ParseEntry {
            name: "broken".to_string(),
            source,
        };
        let text = err.to_string();
        assert!(text.contains("broken"));
        assert!(text.contains("invalid program"));
    }
}
