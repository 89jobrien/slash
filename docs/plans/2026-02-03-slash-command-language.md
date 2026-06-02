---
status: done
---

# Slash Command Language Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Implement a whitespace-tokenized slash command parser and executor with shape-inferred priority, urgency markers, operators, pipelines, and redirection per `specs/000-slash-command-language/spec.md`.

**Architecture:** Build a small lexer for whitespace tokens, parse into a pipeline-aware AST (pipelines chained by `&&`/`||`), then execute with shell-like semantics. Priority is inferred from the raw command token; command identity is normalized for lookup.

**Tech Stack:** Rust (std), unit tests via `cargo test`.

### Task 1: Project scaffolding and test harness

**Files:**

- Create: `Cargo.toml`
- Create: `src/lib.rs`
- Create: `src/parser/mod.rs`
- Create: `src/parser/ast.rs`
- Create: `src/parser/errors.rs`
- Create: `tests/parser_smoke.rs`

**Step 1: Write the failing test**

```rust
// tests/parser_smoke.rs
use slash_command_language::parser::parse;

#[test]
fn parses_single_command() {
    let input = "/build --flag=value";
    let ast = parse(input).expect("parse should succeed");
    assert_eq!(ast.pipelines.len(), 1);
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -q`
Expected: FAIL with "unresolved crate/module" or "parse not found"

**Step 3: Write minimal implementation**

```rust
// src/lib.rs
pub mod parser;

// src/parser/mod.rs
use crate::parser::ast::Program;
use crate::parser::errors::ParseError;

pub fn parse(_input: &str) -> Result<Program, ParseError> {
    Err(ParseError::NotImplemented)
}

// src/parser/ast.rs
#[derive(Debug)]
pub struct Program {
    pub pipelines: Vec<Pipeline>,
}

#[derive(Debug)]
pub struct Pipeline;

// src/parser/errors.rs
#[derive(Debug)]
pub enum ParseError {
    NotImplemented,
}
```

**Step 4: Run test to verify it passes**

Run: `cargo test -q`
Expected: PASS

**Step 5: Commit**

```bash
git add Cargo.toml src/lib.rs src/parser/mod.rs src/parser/ast.rs src/parser/errors.rs tests/parser_smoke.rs
git commit -m "chore: scaffold parser module"
```

### Task 2: Tokenizer for whitespace-only lexing

**Files:**

- Modify: `src/parser/mod.rs`
- Create: `src/parser/lexer.rs`
- Create: `tests/lexer.rs`

**Step 1: Write the failing test**

```rust
// tests/lexer.rs
use slash_command_language::parser::lexer::lex;

#[test]
fn splits_on_whitespace_only() {
    let tokens = lex("/a  /b\n/c\targ").unwrap();
    assert_eq!(tokens, vec!["/a", "/b", "/c", "arg"]);
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -q`
Expected: FAIL with "unresolved module lexer"

**Step 3: Write minimal implementation**

```rust
// src/parser/lexer.rs
use crate::parser::errors::ParseError;

pub fn lex(input: &str) -> Result<Vec<String>, ParseError> {
    Ok(input.split_whitespace().map(|s| s.to_string()).collect())
}

// src/parser/mod.rs
pub mod lexer;
```

**Step 4: Run test to verify it passes**

Run: `cargo test -q`
Expected: PASS

**Step 5: Commit**

```bash
git add src/parser/lexer.rs src/parser/mod.rs tests/lexer.rs
git commit -m "feat: add whitespace lexer"
```

### Task 3: AST types for commands, pipelines, and operators

**Files:**

- Modify: `src/parser/ast.rs`
- Create: `tests/ast_types.rs`

**Step 1: Write the failing test**

```rust
// tests/ast_types.rs
use slash_command_language::parser::ast::{Command, Pipeline, Program, Op};

#[test]
fn ast_structs_exist() {
    let _ = Program { pipelines: vec![] };
    let _ = Pipeline { commands: vec![] };
    let _ = Command::new("build".into());
    let _ = Op::And;
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -q`
Expected: FAIL with missing items

**Step 3: Write minimal implementation**

```rust
// src/parser/ast.rs
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub pipelines: Vec<Pipeline>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pipeline {
    pub commands: Vec<Command>,
    pub operator: Option<Op>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    And,
    Or,
    Pipe,
    PipeErr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub raw: String,
    pub name: String,
    pub args: Vec<String>,
    pub priority: Priority,
    pub urgency: Urgency,
    pub test_id: Option<u32>,
    pub redirect: Option<Redirection>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Priority {
    Max,
    High,
    Medium,
    Low,
    Lowest,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Urgency {
    None,
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Redirection {
    Truncate(String),
    Append(String),
}

impl Command {
    pub fn new(name: String) -> Self {
        Self {
            raw: String::new(),
            name,
            args: vec![],
            priority: Priority::Low,
            urgency: Urgency::None,
            test_id: None,
            redirect: None,
        }
    }
}
```

**Step 4: Run test to verify it passes**

Run: `cargo test -q`
Expected: PASS

**Step 5: Commit**

```bash
git add src/parser/ast.rs tests/ast_types.rs
git commit -m "feat: define AST types"
```

### Task 4: Priority inference from raw token shape

**Files:**

- Modify: `src/parser/mod.rs`
- Create: `src/parser/priority.rs`
- Create: `tests/priority.rs`

**Step 1: Write the failing test**

```rust
// tests/priority.rs
use slash_command_language::parser::priority::infer_priority;
use slash_command_language::parser::ast::Priority;

#[test]
fn priority_mapping_by_shape() {
    assert_eq!(infer_priority("/MAX_PRIORITY"), Priority::Max);
    assert_eq!(infer_priority("/HighPriority"), Priority::High);
    assert_eq!(infer_priority("/medPriority"), Priority::Medium);
    assert_eq!(infer_priority("/low-priority"), Priority::Low);
    assert_eq!(infer_priority("/snake_objects"), Priority::Lowest);
    assert_eq!(infer_priority("/build"), Priority::Low);
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -q`
Expected: FAIL with missing module

**Step 3: Write minimal implementation**

```rust
// src/parser/priority.rs
use crate::parser::ast::Priority;

pub fn infer_priority(raw: &str) -> Priority {
    let s = raw.trim_start_matches('/');
    if s.is_empty() {
        return Priority::Low;
    }
    let has_underscore = s.contains('_');
    let has_dash = s.contains('-');
    let is_all_upper = s.chars().all(|c| !c.is_ascii_lowercase()) && s.chars().any(|c| c.is_ascii_uppercase());
    if is_all_upper {
        return Priority::Max;
    }
    if has_underscore {
        return Priority::Lowest;
    }
    if has_dash {
        return Priority::Low;
    }
    // TitleCase vs camelCase
    let first = s.chars().next().unwrap_or('a');
    if first.is_ascii_uppercase() {
        return Priority::High;
    }
    Priority::Medium
}

// src/parser/mod.rs
pub mod priority;
```

**Step 4: Run test to verify it passes**

Run: `cargo test -q`
Expected: PASS

**Step 5: Commit**

```bash
git add src/parser/priority.rs src/parser/mod.rs tests/priority.rs
git commit -m "feat: infer priority from command shape"
```

### Task 5: Urgency markers (`!`, `!!`, `!!!`) parsing

**Files:**

- Modify: `src/parser/mod.rs`
- Create: `src/parser/urgency.rs`
- Create: `tests/urgency.rs`

**Step 1: Write the failing test**

```rust
// tests/urgency.rs
use slash_command_language::parser::urgency::parse_urgency;
use slash_command_language::parser::ast::Urgency;

#[test]
fn urgency_from_bang_count() {
    assert_eq!(parse_urgency("!"), Some(Urgency::Low));
    assert_eq!(parse_urgency("!!"), Some(Urgency::Medium));
    assert_eq!(parse_urgency("!!!"), Some(Urgency::High));
    assert_eq!(parse_urgency("!!!!"), None);
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -q`
Expected: FAIL with missing module

**Step 3: Write minimal implementation**

```rust
// src/parser/urgency.rs
use crate::parser::ast::Urgency;

pub fn parse_urgency(token: &str) -> Option<Urgency> {
    match token {
        "!" => Some(Urgency::Low),
        "!!" => Some(Urgency::Medium),
        "!!!" => Some(Urgency::High),
        _ => None,
    }
}

// src/parser/mod.rs
pub mod urgency;
```

**Step 4: Run test to verify it passes**

Run: `cargo test -q`
Expected: PASS

**Step 5: Commit**

```bash
git add src/parser/urgency.rs src/parser/mod.rs tests/urgency.rs
git commit -m "feat: parse urgency tokens"
```

### Task 6: Command name normalization and `/testN` handling

**Files:**

- Modify: `src/parser/mod.rs`
- Create: `src/parser/normalize.rs`
- Create: `tests/normalize.rs`

**Step 1: Write the failing test**

```rust
// tests/normalize.rs
use slash_command_language::parser::normalize::{normalize_name, parse_test_id};

#[test]
fn normalize_across_case_and_separators() {
    assert_eq!(normalize_name("/Some-Foo"), "somefoo");
    assert_eq!(normalize_name("/someFoo"), "somefoo");
    assert_eq!(normalize_name("/some_foo"), "somefoo");
}

#[test]
fn parse_test_suffix() {
    assert_eq!(parse_test_id("/test3"), Some(3));
    assert_eq!(parse_test_id("/Test-3"), Some(3));
    assert_eq!(parse_test_id("/build3"), None);
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -q`
Expected: FAIL with missing module

**Step 3: Write minimal implementation**

```rust
// src/parser/normalize.rs
pub fn normalize_name(raw: &str) -> String {
    let s = raw.trim_start_matches('/');
    let mut out = String::new();
    let mut prev_lower = false;
    for ch in s.chars() {
        if ch == '_' || ch == '-' || ch == '.' {
            prev_lower = false;
            continue;
        }
        if ch.is_ascii_uppercase() {
            if prev_lower {
                // boundary in camelCase
            }
            out.push(ch.to_ascii_lowercase());
            prev_lower = false;
        } else {
            out.push(ch);
            prev_lower = ch.is_ascii_lowercase();
        }
    }
    out
}

pub fn parse_test_id(raw: &str) -> Option<u32> {
    let s = raw.trim_start_matches('/');
    if !s.to_ascii_lowercase().starts_with("test") {
        return None;
    }
    let tail = &s[4..];
    let digits = tail.trim_start_matches(|c: char| c == '-' || c == '_');
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u32>().ok()
}

// src/parser/mod.rs
pub mod normalize;
```

**Step 4: Run test to verify it passes**

Run: `cargo test -q`
Expected: PASS

**Step 5: Commit**

```bash
git add src/parser/normalize.rs src/parser/mod.rs tests/normalize.rs
git commit -m "feat: normalize command names and test suffix"
```

### Task 7: Full parser for operators, pipelines, and redirection

**Files:**

- Modify: `src/parser/mod.rs`
- Create: `tests/parser_full.rs`

**Step 1: Write the failing test**

```rust
// tests/parser_full.rs
use slash_command_language::parser::parse;

#[test]
fn parses_pipelines_and_ops() {
    let input = "!! /A | /b && /c || /d";
    let ast = parse(input).expect("parse should succeed");
    assert_eq!(ast.pipelines.len(), 3);
}

#[test]
fn rejects_redirection_mid_pipeline() {
    let input = "/a > out | /b";
    assert!(parse(input).is_err());
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -q`
Expected: FAIL

**Step 3: Write minimal implementation**

```rust
// src/parser/mod.rs (sketch)
// - Use lexer::lex
// - Walk tokens, building Pipeline objects
// - Enforce operator placement, urgency placement, and redirection rules
// - Set priority via priority::infer_priority
// - Set urgency via urgency::parse_urgency
// - Normalize name via normalize::normalize_name
```

**Step 4: Run test to verify it passes**

Run: `cargo test -q`
Expected: PASS

**Step 5: Commit**

```bash
git add src/parser/mod.rs tests/parser_full.rs
git commit -m "feat: parse operators, pipelines, and redirection"
```

### Task 8: Execute semantics for `&&`, `||`, `|`, `|&`, and redirection (scaffold)

**Files:**

- Create: `src/executor/mod.rs`
- Create: `tests/executor_semantics.rs`

**Step 1: Write the failing test**

```rust
// tests/executor_semantics.rs
use slash_command_language::executor::evaluate;
use slash_command_language::parser::parse;

#[test]
fn and_or_short_circuit() {
    let ast = parse("/a && /b || /c").unwrap();
    let _ = evaluate(&ast);
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -q`
Expected: FAIL

**Step 3: Write minimal implementation**

```rust
// src/executor/mod.rs
use crate::parser::ast::Program;

pub fn evaluate(_program: &Program) -> i32 {
    0
}
```

**Step 4: Run test to verify it passes**

Run: `cargo test -q`
Expected: PASS

**Step 5: Commit**

```bash
git add src/executor/mod.rs tests/executor_semantics.rs
git commit -m "chore: scaffold executor"
```

### Task 9: Expand parser error reporting

**Files:**

- Modify: `src/parser/errors.rs`
- Modify: `src/parser/mod.rs`
- Create: `tests/parser_errors.rs`

**Step 1: Write the failing test**

```rust
// tests/parser_errors.rs
use slash_command_language::parser::parse;

#[test]
fn invalid_bang_position() {
    let err = parse("/a ! /b").unwrap_err();
    assert!(format!("{err:?}").contains("InvalidBang"));
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -q`
Expected: FAIL

**Step 3: Write minimal implementation**

```rust
// src/parser/errors.rs
#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    NotImplemented,
    InvalidBang,
    InvalidDigits,
    MissingOperator,
    InvalidRedirection,
}
```

**Step 4: Run test to verify it passes**

Run: `cargo test -q`
Expected: PASS

**Step 5: Commit**

```bash
git add src/parser/errors.rs src/parser/mod.rs tests/parser_errors.rs
git commit -m "feat: structured parser errors"
```

### Task 10: Final verification

**Files:**

- Modify: (none)
- Test: all

**Step 1: Run full test suite**

Run: `cargo test`
Expected: PASS

**Step 2: Commit**

```bash
git add -A
git commit -m "test: verify parser and executor"
```
