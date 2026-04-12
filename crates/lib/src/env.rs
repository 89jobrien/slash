use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;

/// Loads variables from a `.slenv` file via dotenvy and resolves `$KEY` / `${KEY}` references.
///
/// Resolution order: `.slenv` values first, then process environment as fallback.
pub struct SlenvLoader {
    pub vars: HashMap<String, String>,
}

impl SlenvLoader {
    /// Load from a `.slenv` file in `dir`. Returns an empty loader if the file doesn't exist.
    pub fn load(dir: &Path) -> Self {
        let path = dir.join(".slenv");
        let vars = match dotenvy::from_path_iter(&path) {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
            Err(_) => HashMap::new(),
        };
        Self { vars }
    }

    /// Load from an in-memory string (for testing).
    pub fn from_content(content: &str) -> Self {
        let vars = dotenvy::from_read_iter(Cursor::new(content.to_owned()))
            .filter_map(|r| r.ok())
            .collect();
        Self { vars }
    }

    /// Create an empty loader (no .slenv file).
    pub fn empty() -> Self {
        Self { vars: HashMap::new() }
    }

    /// Resolve `$KEY` and `${KEY}` references in a string.
    ///
    /// Resolution order: `.slenv` first, then `std::env::var` as fallback.
    /// Unresolved keys are left as-is.
    pub fn resolve(&self, input: &str) -> String {
        let mut result = String::with_capacity(input.len());
        let bytes = input.as_bytes();
        let len = bytes.len();
        let mut i = 0;

        while i < len {
            if bytes[i] == b'$' && i + 1 < len {
                if bytes[i + 1] == b'{' {
                    // ${KEY} form
                    if let Some(close) = input[i + 2..].find('}') {
                        let key = &input[i + 2..i + 2 + close];
                        if let Some(val) = self.lookup(key) {
                            result.push_str(&val);
                        } else {
                            result.push_str(&input[i..i + 3 + close]);
                        }
                        i += 3 + close;
                        continue;
                    }
                } else if bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_' {
                    // $KEY form — key is [A-Za-z0-9_]+
                    let start = i + 1;
                    let mut end = start;
                    while end < len && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                        end += 1;
                    }
                    let key = &input[start..end];
                    if let Some(val) = self.lookup(key) {
                        result.push_str(&val);
                    } else {
                        result.push_str(&input[i..end]);
                    }
                    i = end;
                    continue;
                }
            }
            result.push(bytes[i] as char);
            i += 1;
        }

        result
    }

    fn lookup(&self, key: &str) -> Option<String> {
        self.vars
            .get(key)
            .cloned()
            .or_else(|| std::env::var(key).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_from_slenv() {
        let mut loader = SlenvLoader::empty();
        loader.vars.insert("NAME".to_string(), "world".to_string());
        assert_eq!(loader.resolve("hello $NAME"), "hello world");
        assert_eq!(loader.resolve("hello ${NAME}!"), "hello world!");
    }

    #[test]
    fn resolve_falls_back_to_process_env() {
        let loader = SlenvLoader::empty();
        let result = loader.resolve("$HOME");
        assert!(!result.starts_with('$'));
    }

    #[test]
    fn unresolved_key_left_as_is() {
        let loader = SlenvLoader::empty();
        assert_eq!(loader.resolve("$NONEXISTENT_SLASH_VAR_XYZ"), "$NONEXISTENT_SLASH_VAR_XYZ");
    }

    #[test]
    fn no_dollar_sign_unchanged() {
        let loader = SlenvLoader::empty();
        assert_eq!(loader.resolve("hello world"), "hello world");
    }

    #[test]
    fn from_str_loads_vars() {
        let loader = SlenvLoader::from_content("FOO=bar\nBAZ=quoted");
        assert_eq!(loader.vars.get("FOO").unwrap(), "bar");
        assert_eq!(loader.vars.get("BAZ").unwrap(), "quoted");
    }
}
