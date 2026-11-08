//! Provides `/find` path matching and optional content search.

use std::path::PathBuf;

use slash_lang::parser::ast::Arg;

use crate::command::{MethodDef, SlashCommand};
use crate::executor::{CommandOutput, ExecutionError, PipeValue};

/// Typed methods for `/find`. Adding a variant here forces exhaustive handling in `execute`.
enum FindMethod {
    Content(Option<String>),
}

impl TryFrom<&Arg> for FindMethod {
    type Error = ExecutionError;
    fn try_from(arg: &Arg) -> Result<Self, Self::Error> {
        match arg.name.as_str() {
            "content" => Ok(Self::Content(arg.value_str())),
            other => Err(ExecutionError::Runner(format!(
                "/find: unknown method '.{other}'"
            ))),
        }
    }
}

/// `/find(pattern)` — search for files matching a glob pattern.
///
/// `/find(src/**/*.rs)` — list matching file paths, one per line.
/// `/find(src/**/*.rs).content(needle)` — search matching files' contents for a string.
///
/// Pure Rust directory walking + pattern matching. No subprocess. Content search
/// is UTF-8 only: files that fail to decode as UTF-8 are silently skipped rather
/// than matched byte-for-byte.
pub struct Find;

impl SlashCommand for Find {
    fn name(&self) -> &str {
        "find"
    }

    fn methods(&self) -> &[MethodDef] {
        static METHODS: [MethodDef; 1] = [MethodDef::with_value("content")];
        &METHODS
    }

    fn execute(
        &self,
        primary: Option<&str>,
        args: &[Arg],
        _input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        let methods: Vec<FindMethod> = args
            .iter()
            .map(FindMethod::try_from)
            .collect::<Result<_, _>>()?;

        let pattern = primary.ok_or_else(|| {
            ExecutionError::Runner("/find requires a pattern: /find(src/**/*.rs)".into())
        })?;

        let content_filter: Option<String> = methods.into_iter().find_map(|m| match m {
            FindMethod::Content(v) => v,
        });

        let paths = glob_walk(pattern)?;

        let result = if let Some(needle) = content_filter {
            // Search file contents for the needle.
            let mut matches = Vec::new();
            for path in &paths {
                if let Ok(content) = std::fs::read_to_string(path) {
                    for (line_num, line) in content.lines().enumerate() {
                        if line.contains(&*needle) {
                            matches.push(format!("{}:{}:{}", path.display(), line_num + 1, line));
                        }
                    }
                }
            }
            matches.join("\n")
        } else {
            // Just list matching paths.
            paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join("\n")
        };

        if result.is_empty() {
            return Ok(CommandOutput::ok());
        }

        let mut out = result;
        out.push('\n');
        Ok(CommandOutput::with_stdout(out.into_bytes()))
    }
}

/// Caps how many directory levels `**` is allowed to descend, so a pattern like
/// `/find(**/*.rs)` run against a deeply nested or symlink-cyclic tree cannot
/// recurse unboundedly.
const MAX_RECURSION_DEPTH: usize = 64;

/// Walk directories matching a glob-like pattern.
///
/// Supports `*` (any segment), `**` (recursive), and `?` (single char).
/// This is a minimal implementation — no external crate dependency.
fn glob_walk(pattern: &str) -> Result<Vec<PathBuf>, ExecutionError> {
    // TODO(find-hardening): add ignore-file support.
    let mut results = Vec::new();
    let parts: Vec<&str> = pattern.split('/').collect();
    walk_recursive(&PathBuf::from("."), &parts, 0, 0, &mut results);
    results.sort();
    Ok(results)
}

// qual:allow(iosp) reason: "recursive directory walker inherently mixes traversal logic with I/O"
fn walk_recursive(
    dir: &PathBuf,
    parts: &[&str],
    depth: usize,
    recursion_depth: usize,
    results: &mut Vec<PathBuf>,
) {
    if depth >= parts.len() || recursion_depth > MAX_RECURSION_DEPTH {
        return;
    }

    let part = parts[depth];
    let is_last = depth == parts.len() - 1;

    if part == "**" {
        // Match zero or more directories.
        // Try skipping ** (depth + 1 at current dir).
        walk_recursive(dir, parts, depth + 1, recursion_depth, results);

        // Try descending into each subdirectory with ** still active.
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk_recursive(&path, parts, depth, recursion_depth + 1, results);
                }
            }
        }
    } else {
        // Match against entries in this directory.
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let name_str = name.to_string_lossy();
                if glob_matches(part, &name_str) {
                    let path = entry.path();
                    if is_last {
                        if path.is_file() {
                            results.push(path);
                        }
                    } else if path.is_dir() {
                        walk_recursive(&path, parts, depth + 1, recursion_depth + 1, results);
                    }
                }
            }
        }
    }
}

/// Simple glob matching: `*` matches any sequence, `?` matches one char.
fn glob_matches(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    glob_match_inner(&p, 0, &n, 0)
}

// qual:allow(iosp) reason: "recursive glob matching inherently mixes pattern logic with calls"
fn glob_match_inner(p: &[char], pi: usize, n: &[char], ni: usize) -> bool {
    if pi == p.len() {
        return ni == n.len();
    }
    if p[pi] == '*' {
        // Try matching * against 0..=remaining chars.
        for skip in 0..=(n.len() - ni) {
            if glob_match_inner(p, pi + 1, n, ni + skip) {
                return true;
            }
        }
        false
    } else if p[pi] == '?' {
        ni < n.len() && glob_match_inner(p, pi + 1, n, ni + 1)
    } else {
        ni < n.len() && p[pi] == n[ni] && glob_match_inner(p, pi + 1, n, ni + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slash_lang::parser::ast::Arg;
    use slash_lang::parser::segment::Segment;

    fn content_arg(value: &str) -> Arg {
        Arg {
            name: "content".to_string(),
            value: Some(vec![Segment::Literal(value.to_string())]),
        }
    }

    #[test]
    fn missing_pattern_is_an_error() {
        let find = Find;
        let result = find.execute(None, &[], None);
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("requires a pattern")),
            _ => panic!("expected runner error"),
        }
    }

    #[test]
    fn unknown_method_is_an_error() {
        let find = Find;
        let bad = Arg {
            name: "bogus".to_string(),
            value: None,
        };
        let result = find.execute(Some("Cargo.toml"), &[bad], None);
        match result {
            Err(ExecutionError::Runner(msg)) => assert!(msg.contains("unknown method")),
            _ => panic!("expected runner error"),
        }
    }

    #[test]
    fn lists_matching_paths_without_content_filter() {
        let find = Find;
        let out = find
            .execute(Some("Cargo.toml"), &[], None)
            .expect("find should succeed");
        let stdout = String::from_utf8(out.stdout.expect("expected stdout")).expect("utf8");
        assert!(stdout.contains("Cargo.toml"));
    }

    #[test]
    fn no_matches_returns_empty_ok_output() {
        let find = Find;
        let out = find
            .execute(Some("definitely-not-a-real-file-xyz.rs"), &[], None)
            .expect("find should succeed");
        assert!(out.stdout.is_none());
        assert!(out.success);
    }

    #[test]
    fn content_filter_finds_matching_lines() {
        let find = Find;
        let out = find
            .execute(Some("Cargo.toml"), &[content_arg("workspace")], None)
            .expect("find should succeed");
        let stdout = String::from_utf8(out.stdout.expect("expected stdout")).expect("utf8");
        assert!(stdout.contains("Cargo.toml"));
        assert!(stdout.contains("workspace"));
    }

    #[test]
    fn content_filter_with_no_matches_returns_empty_ok() {
        let find = Find;
        let out = find
            .execute(
                Some("Cargo.toml"),
                &[content_arg("definitely-absent-needle-xyz")],
                None,
            )
            .expect("find should succeed");
        assert!(out.stdout.is_none());
        assert!(out.success);
    }

    #[test]
    fn recursive_glob_matches_nested_files() {
        let paths = glob_walk("src/**/*.rs").expect("glob_walk should succeed");
        assert!(!paths.is_empty());
    }

    #[test]
    fn recursion_depth_cap_stops_walk_without_erroring() {
        let mut results = Vec::new();
        let parts = ["**", "*.rs"];
        walk_recursive(
            &PathBuf::from("."),
            &parts,
            0,
            MAX_RECURSION_DEPTH + 1,
            &mut results,
        );
        assert!(results.is_empty());
    }

    #[test]
    fn glob_matches_question_mark_wildcard() {
        assert!(glob_matches("Carg?.toml", "Cargo.toml"));
        assert!(!glob_matches("Carg?.toml", "Cargo2.toml"));
    }

    #[test]
    fn glob_matches_star_wildcard() {
        assert!(glob_matches("*.toml", "Cargo.toml"));
        assert!(!glob_matches("*.toml", "Cargo.rs"));
    }

    #[test]
    fn glob_matches_rejects_mismatched_length() {
        assert!(!glob_matches("abc", "ab"));
        assert!(!glob_matches("ab", "abc"));
    }
}
