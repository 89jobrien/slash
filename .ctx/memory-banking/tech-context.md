# Tech Context: slash

## Stack

- Language: Rust, edition 2021, MSRV 1.85
- Build: cargo workspace, 5 crates
- Testing: cargo nextest, proptest for fuzzing
- External dep: `slashcrux` crate (shared types with crux)
- Optional dep: `obfsck` (feature-gated builtin)

## Workspace crates

| Crate           | Path             | Role                                     |
| --------------- | ---------------- | ---------------------------------------- |
| `slash-lang`    | `crates/lang`    | Lexer, parser, AST                       |
| `slash-lib`     | `crates/lib`     | Executor, builtins, registry, re-exports |
| `slash-core`    | `crates/core`    | ExecutionPlan compiler, command/env/exec |
| `slash-cmd`     | `crates/cmd`     | CLI binary                               |
| `slash-testing` | `crates/testing` | Proptest strategies                      |

## Key dependencies

- `proptest = "1"` (workspace)
- `thiserror = "2"` (workspace)
- `slashcrux` (external, crates.io)

## Build commands

```bash
cargo build --all-targets
cargo nextest run
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

## Constraints

- No `.github/workflows/` — CI not yet configured
- `obfsck` builtin behind feature flag (default on)
- No quoting/escaping in tokenizer — ASCII whitespace only
