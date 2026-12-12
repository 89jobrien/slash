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
            other => Err(ExecutionError::CommandFailed {
                command: "find".to_string(),
                message: format!("unknown method '.{other}'"),
            }),
        }
    }
}

/// `/find(pattern)` — search for files matching a glob pattern.
///
/// `/find(src/**/*.rs)` — list matching file paths, one per line.
/// `/find(src).content(TODO)` — search file contents for a string.
///
/// Pure Rust directory walking + pattern matching. No subprocess.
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

        let pattern = primary.ok_or_else(|| ExecutionError::CommandFailed {
            command: "find".to_string(),
            message: "requires a pattern: /find(src/**/*.rs)".to_string(),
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

/// Walk directories matching a glob-like pattern.
///
/// Supports `*` (any segment), `**` (recursive), and `?` (single char).
/// This is a minimal implementation — no external crate dependency.
fn glob_walk(pattern: &str) -> Result<Vec<PathBuf>, ExecutionError> {
    // TODO(find-hardening): add traversal limits, ignore-file support, and binary-safe content search.
    let mut results = Vec::new();
    let parts: Vec<&str> = pattern.split('/').collect();
    walk_recursive(&PathBuf::from("."), &parts, 0, &mut results);
    results.sort();
    Ok(results)
}

// qual:allow(iosp) reason: "recursive directory walker inherently mixes traversal logic with I/O"
fn walk_recursive(dir: &PathBuf, parts: &[&str], depth: usize, results: &mut Vec<PathBuf>) {
    if depth >= parts.len() {
        return;
    }

    let part = parts[depth];
    let is_last = depth == parts.len() - 1;

    if part == "**" {
        // Match zero or more directories.
        // Try skipping ** (depth + 1 at current dir).
        walk_recursive(dir, parts, depth + 1, results);

        // Try descending into each subdirectory with ** still active.
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk_recursive(&path, parts, depth, results);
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
                        walk_recursive(&path, parts, depth + 1, results);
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
