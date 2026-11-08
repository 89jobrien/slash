//! Locates and loads `slash.toml` config files.

use std::path::{Path, PathBuf};

use super::{CommandConfig, ConfigError};

/// The config file name searched for by [`discover_config`].
const CONFIG_FILE_NAME: &str = "slash.toml";

/// Walks `start_dir` and its ancestors looking for a `slash.toml` file.
///
/// Returns the first match, or `None` if no ancestor contains one.
pub fn discover_config(start_dir: &Path) -> Option<PathBuf> {
    start_dir.ancestors().find_map(|dir| {
        let candidate = dir.join(CONFIG_FILE_NAME);
        candidate.is_file().then_some(candidate)
    })
}

/// Resolves the effective config path: `override_path` if given, else the result of
/// [`discover_config`] starting from `start_dir`.
pub fn resolve_config_path(start_dir: &Path, override_path: Option<&Path>) -> Option<PathBuf> {
    match override_path {
        Some(path) => Some(path.to_path_buf()),
        None => discover_config(start_dir),
    }
}

/// Reads and deserializes a `slash.toml` file at `path`.
pub fn load_config(path: &Path) -> Result<CommandConfig, ConfigError> {
    let content = std::fs::read_to_string(path).map_err(ConfigError::Io)?;
    toml::from_str(&content).map_err(ConfigError::Toml)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Creates a unique temp directory for a test, cleaned up on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("slash-config-test-{label}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).expect("failed to create temp dir");
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn discover_config_finds_file_in_ancestor_directory() {
        let root = TempDir::new("discover-found");
        let nested = root.path().join("a").join("b");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(root.path().join(CONFIG_FILE_NAME), "").unwrap();

        let found = discover_config(&nested);
        assert_eq!(found, Some(root.path().join(CONFIG_FILE_NAME)));
    }

    #[test]
    fn discover_config_returns_none_when_absent() {
        let root = TempDir::new("discover-absent");
        let found = discover_config(root.path());
        assert_eq!(found, None);
    }

    #[test]
    fn resolve_config_path_prefers_override() {
        let root = TempDir::new("resolve-override");
        std::fs::write(root.path().join(CONFIG_FILE_NAME), "").unwrap();
        let override_path = Path::new("/explicit/override.toml");

        let resolved = resolve_config_path(root.path(), Some(override_path));
        assert_eq!(resolved, Some(override_path.to_path_buf()));
    }

    #[test]
    fn resolve_config_path_falls_back_to_discovery_without_override() {
        let root = TempDir::new("resolve-discover");
        std::fs::write(root.path().join(CONFIG_FILE_NAME), "").unwrap();

        let resolved = resolve_config_path(root.path(), None);
        assert_eq!(resolved, Some(root.path().join(CONFIG_FILE_NAME)));
    }

    #[test]
    fn load_config_reads_valid_toml() {
        let root = TempDir::new("load-valid");
        let path = root.path().join(CONFIG_FILE_NAME);
        std::fs::write(
            &path,
            r#"
                [[command]]
                kind = "workflow"
                name = "greet"
                program = "/echo(hi)"
            "#,
        )
        .unwrap();

        let config = load_config(&path).expect("should load");
        assert_eq!(config.command.len(), 1);
        assert_eq!(config.command[0].name, "greet");
    }

    #[test]
    fn load_config_missing_file_is_io_error() {
        let result = load_config(Path::new("/definitely/not/a/real/path/slash.toml"));
        match result {
            Err(ConfigError::Io(_)) => {}
            other => panic!("expected an Io error, got {other:?}"),
        }
    }

    #[test]
    fn load_config_malformed_toml_is_toml_error() {
        let root = TempDir::new("load-malformed");
        let path = root.path().join(CONFIG_FILE_NAME);
        std::fs::write(&path, "this is not [ valid toml").unwrap();

        let result = load_config(&path);
        match result {
            Err(ConfigError::Toml(_)) => {}
            other => panic!("expected a Toml error, got {other:?}"),
        }
    }
}
