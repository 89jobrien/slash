# Slash — Agent Operating Guide

This file instructs AI coding agents (Codex, Claude, Copilot, or any shell-capable
LLM agent) how to work effectively in the Slash codebase.

## Identity

You are working on **Slash**, a command orchestration language for AI agents.
Commands are embedded in config (e.g., `settings.json`) and evaluated by a
Rust parser and executor. The workspace has five edition-2021 product crates
plus an edition-2024 `xtask` shim.

## Primary Toolkit

Development uses standard Rust commands. `cargo xtask <command>` is also available and
delegates to the installed `taskit` binary.

| Command                                     | Purpose                                |
| ------------------------------------------- | -------------------------------------- |
| `cargo build`                               | Build all crates                       |
| `cargo nextest run`                         | Run all tests                          |
| `cargo nextest run <test_name>`             | Run a single test                      |
| `cargo clippy --all-targets -- -D warnings` | Lint all targets (deny all warnings)   |
| `cargo fmt --all -- --check`                | Check formatting without modifying     |
| `cargo fmt --all`                           | Auto-format all Rust code              |
| `cargo doc --workspace --no-deps --open`    | Build and open workspace documentation |

## Workspace Layout

```text
slash/
├── crates/
│   ├── lang/      # Lexer, parser, AST — command tokenization & parsing
│   ├── lib/       # Executor, SlashCommand trait, CommandRegistry, builtins
│   ├── core/      # Command ports, environment resolution, execution engine
│   ├── cmd/       # CLI binary (slash)
│   └── testing/   # Proptest strategies and test harness
├── fuzz/          # Fuzzing targets
├── Cargo.toml     # Workspace config
├── CLAUDE.md      # Project guidance (this file's source)
├── mise.toml      # Toolchain and task definitions
└── xtask/         # cargo xtask shim that delegates to taskit
```

## Code Conventions

### Rust (Edition 2021)

- **Toolchain**: Rust 1.88+; `mise.toml` selects Rust 1.94
- **Line width**: 100 characters
- **Linting**: `cargo clippy --all-targets -- -D warnings`
- **Error handling**: `thiserror`-based custom errors, propagate with `?`
- **Naming**: PascalCase structs/enums, snake_case functions/variables,
  SCREAMING_SNAKE_CASE constants
- **Imports**: Group by external crate, then std
- **Tests**: Unit tests in `mod tests {}`, integration tests in `tests/`

### Commit Messages

Follow conventional format — type + scope optional:

```text
feat: add optional command syntax
fix(parser): handle urgency after redirect
refactor(executor): simplify pipe context handling
```

## Key Design Constraints

- **Tokenization**: ASCII whitespace outside balanced parentheses — no quoting, no escaping.
  Variable references (`$KEY`, `${KEY}`) recognized structurally at lex time,
  resolved at execution.
- **Priority inference**: Inferred from token shape (casing/separators), not
  declared. `ALL_CAPS` = Max, `TitleCase` = High, `camelCase` = Medium,
  `kebab-case`/lowercase = Low, `snake_case` = Lowest.
- **Urgency suffixes**: `!`/`!!`/`!!!` are attached to command tokens, not prefixes.
- **Digits in command names**: Only allowed in the `/test` family (`/test3`, `/Test-3`).

## Core Data Structures

| Type                 | Module       | Role                                             |
| -------------------- | ------------ | ------------------------------------------------ |
| `Program`            | `slash-lang` | Root AST containing `Vec<Pipeline>`              |
| `Pipeline`           | `slash-lang` | Commands chained by `                            | `/` | &`  |
| `Command`            | `slash-lang` | Single slash-command with optional pipe/redirect |
| `ExecutionContext`   | `slashcrux`  | Shared context for optional-command accumulation |
| `SlashCommand` trait | `slash-lib`  | Trait for command implementations                |
| `CommandRegistry`    | `slash-lib`  | Registry of builtins and user commands           |

## Builtin Commands

| Command   | Feature | Description                                                         | Source                    |
| --------- | ------- | ------------------------------------------------------------------- | ------------------------- |
| `/echo`   | always  | Produce text output                                                 | `crates/lib/src/builtins` |
| `/read`   | always  | Read file contents                                                  | `crates/lib/src/builtins` |
| `/write`  | always  | Write stdin to file                                                 | `crates/lib/src/builtins` |
| `/exec`   | feature | Run shell command (opt-in `exec` feature, default off; CLI enables) | `crates/lib/src/builtins` |
| `/find`   | always  | Glob-based file search                                              | `crates/lib/src/builtins` |
| `/obfsck` | feature | Redact secrets/PII                                                  | `crates/lib/src/builtins` |

Build without obfsck: `cargo build -p slash-lib --no-default-features`

## Workflow: Implement a Feature

1. **Read CLAUDE.md** — understand priority rules, AST shape, invariants
2. **Identify the crate**:
   - Parser/lexer changes → `slash-lang`
   - Builtin or executor → `slash-lib`
   - Command ports, environment, or executor internals → `slash-core`
   - CLI → `slash`
   - Tests → `slash-testing`
3. **Write tests first** — unit tests in `mod tests {}`, property tests in
   `slash-testing`
4. **Implement** following naming and error-handling conventions
5. **Lint and format**: `cargo clippy --all-targets -- -D warnings && cargo fmt`
6. **Run full suite**: `cargo nextest run`
7. **Commit** with conventional message

## Workflow: Debug a Test Failure

1. **Run failing test**: `cargo nextest run <test_name> -- --nocapture`
2. **Check the returned `ParseError`** for the offending token and position
3. **Inspect AST** in tests via `eprintln!("{:#?}", ast)` for pretty-printing
4. **Search code**: `rg "error message"` to locate the source
5. **Add test case** covering the bug, fix the implementation
6. **Verify**: `cargo nextest run` and `cargo clippy`

## Phases (Optional Guided Workflow)

If the user does not explicitly opt out, every non-trivial task follows phases:

- **ORIENT** (read-only): Read CLAUDE.md, scan crates, understand task scope.
  End by stating what you found.
- **PLAN** (read-only): Propose files to touch, approach, risks. End with
  "Type ACT to proceed".
- **ACT** (read-write): Enter when user approves. Edit files, run commands,
  iterate. Transition to VERIFY automatically.
- **VERIFY** (test): Run `cargo clippy && cargo nextest run`. Report results.
  Return to ACT if failures exist. When green, state readiness and ask SHIP.
- **SHIP** (commit/push): Commit and push. Only with explicit user approval.

Short confirmations like "do it", "act", "go" advance to the next phase.

## Key Invariants

- A command token must be separated from the previous command by `|` or `|&` —
  two slash-commands in sequence without an operator is a parse error.
- Redirection (`>`, `>>`) closes the pipeline — no further commands allowed
  except after `&&`/`||`.
- Urgency (`!`, `!!`, `!!!`) is a trailing command suffix; standalone or leading
  markers are invalid.
- Optional commands (`/foo?`) chained with `|` accumulate outputs into an
  `ExecutionContext` and pass it as JSON to the first non-optional command
  downstream.

## Testing Strategy

- **Unit tests**: Lexer/parser correctness and command execution
- **Property tests**: Randomized input (via `slash-testing` proptest strategies)
- **Integration tests**: End-to-end command execution from Program → output
- **Fuzzing**: Use `fuzz/` targets for parser robustness

Run property tests: `cargo nextest run --package slash-testing`
Run fuzz targets: `cargo fuzz run <target-name> --`

## Environment Variables

Inside executor contexts:

| Variable           | Purpose                                       |
| ------------------ | --------------------------------------------- |
| `$KEY` or `${KEY}` | Variable reference (resolved via SlenvLoader) |

Resolution order: `.slenv` > `.env` > `dotenvx get` > process environment.

## Error Handling

Use `thiserror` for custom error types:

```rust
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("invalid bang suffix at position {position}: {token:?}")]
    InvalidBang { token: String, position: usize },
    #[error("digits not allowed in command name at position {position}: {token:?}")]
    InvalidDigits { token: String, position: usize },
}
```

Propagate with `?` operator. Do not use `unwrap()` in production code.

## Pre-Commit Quality

Before committing, run:

```bash
cargo clippy --all-targets -- -D warnings
cargo fmt --all
cargo nextest run
```

All three must pass. The CI pipeline enforces the same gates.

## Common Tasks

### Add a New Builtin

1. Implement `SlashCommand` in `crates/lib/src/builtins/<name>.rs`
2. Export and register it in `crates/lib/src/builtins/mod.rs`
3. Add feature flag if conditional (e.g., `obfsck` behind `obfsck` feature)
4. Test in `crates/lib/tests/executor_semantics.rs`

### Extend the Parser

1. Add token/keyword handling in `crates/lang/src/parser/lexer.rs` (if needed)
2. Add parsing logic in `crates/lang/src/parser/`
3. Add test cases in `crates/lang/tests/`
4. Update invariants in CLAUDE.md if new constraints introduced

### Optimize Executor

1. Profile with `cargo flamegraph` (requires `flamegraph` cargo tool)
2. Benchmark with `cargo bench` (if benchmarks added)
3. Update the executor loop in `crates/core/src/executor.rs` if execution is slow

## References

- **CLAUDE.md** (this project) — language design, priority rules, env resolution
- **`crates/lang/src/lib.rs`** — public parser API
- **`crates/lib/src/lib.rs`** — facade exports
- **`crates/lib/src/registry.rs`** — `CommandRegistry`
- **`docs/specs/000-slash-command-language/spec.md`** — formal spec

## OPAVS

This repo uses the opavs (Orient-Plan-Act-Verify-Ship) phase discipline.

- Task graph: `.ctx/opavs/tasks.yaml` (managed via `opavs tasks`)
- Memory bank: `.ctx/opavs/memory-bank/` (`active-context.md`, `progress.md`)
- Current phase: `.ctx/opavs/phase` (managed via `opavs phase`, not committed)
