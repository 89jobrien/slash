# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build                                      # build
cargo nextest run                                # run all tests
cargo nextest run <test_name>                    # run a single test (e.g. `splits_on_whitespace_only`)
cargo clippy --all-targets -- -D warnings        # lint
cargo fmt --all -- --check                       # format check
```

## What This Is

An AI agent tool orchestration language. Commands are embedded in config
(e.g., `settings.json`) and evaluated by a Rust hook orchestration module.
The workspace provides parsing, execution, and planning layers.

### Workspace Crates

| Crate           | Role                                                             |
| --------------- | ---------------------------------------------------------------- |
| `slash-lang`    | Lexer, parser, AST                                               |
| `slash-lib`     | Executor, `SlashCommand` trait, `CommandRegistry`, 6 builtins    |
| `slash-core`    | Orchestration layer: `ExecutionPlan`, `program_to_plan` compiler |
| `slash-cmd`     | CLI binary                                                       |
| `slash-testing` | Proptest strategies and harness                                  |

**Shared vocabulary:** `slashcrux` crate provides `ExecutionContext`, `Priority`,
`Urgency`, `StepStatus` shared between slash and crux.

### Builtins

| Command   | Feature            | Description                           |
| --------- | ------------------ | ------------------------------------- |
| `/echo`   | always             | Produce text output                   |
| `/read`   | always             | Read file contents                    |
| `/write`  | always             | Write piped input to file             |
| `/exec`   | always             | Run shell command                     |
| `/find`   | always             | Glob-based file search                |
| `/obfsck` | `obfsck` (default) | Redact secrets/PII via obfsck library |

The `obfsck` builtin is behind a cargo feature flag (`default = ["obfsck"]`).
Build without it: `cargo build -p slash-lib --no-default-features`.

### Key design constraints:

- Tokenization is ASCII whitespace only — no quoting, no escaping.
  Variable references (`$KEY`, `${KEY}`) are recognized structurally at
  lex time but not resolved until execution.
- Priority is inferred from the **shape** of the raw command token
  (casing/separators), not declared explicitly.
- Urgency (`!`/`!!`/`!!!`) is a trailing suffix token, not a prefix.
- Digits are only allowed in the `/test` command family (`/test3`,
  `/Test-3`).

## Priority Inference Rules (FR-008)

| Token shape                    | Priority |
| ------------------------------ | -------- |
| `ALL_CAPS`                     | Max      |
| `TitleCase`                    | High     |
| `camelCase`                    | Medium   |
| `kebab-case` / plain lowercase | Low      |
| `snake_case`                   | Lowest   |

Priority is inferred from the **original raw token** before normalization. Normalization (lowercasing, stripping
separators) is only used for command identity/lookup.

## AST Shape

```text
Program
  └── Vec<Pipeline>           -- chained by && / ||
        └── operator: Option<Op>   -- && or || connecting to next pipeline
        └── Vec<Command>
              └── pipe: Option<Op> -- | or |& connecting to next command within pipeline
```

`&&`/`||` are stored on the `Pipeline` that precedes them. `|`/`|&` are stored on the `Command` that precedes
them. Redirection (`>`, `>>`) is stored on the final command in a pipeline only.

## Key Invariants

- A command token must be separated from the previous command by `|` or `|&` — two slash-commands in sequence
  without an operator is a parse error.
- Redirection (`>`, `>>`) closes the pipeline: no further commands are allowed except after `&&`/`||`.
- Urgency prefix (`!`, `!!`, `!!!`) must appear immediately before the first command in a pipeline; placing it
  before the second command in a pipeline is invalid.

## Optional Commands and Pipe Context

`/foo?` marks a command as optional — its return value may be absent. When
optional commands are chained with `|`, the executor accumulates their
outputs into an `ExecutionContext` (from `slashcrux`) and passes it as JSON
to the first non-optional command at the end of the chain:

```text
/foo? | /bar? | /baz
  |        |       +-- receives ExecutionContext as JSON stdin
  |        +---------- contributes ("bar", value) to context
  +------------------- contributes ("foo", value) to context
```

A non-optional command in the middle of a pipe receives raw `Bytes`
(stdout), not a context. Types: `PipeValue` (either `Bytes` or `Context`),
`CommandRunner` trait, `Execute` trait, `Executor<R>` engine.

## Env Resolution

`SlenvLoader` resolves `$KEY`/`${KEY}` references. Load order:

1. `.slenv` (highest priority)
2. `.env`
3. Encrypted `.env` via `dotenvx get`
4. Process environment (fallback)

## Execution Plan (slash-core)

`program_to_plan()` compiles a `Program` AST into a flat `ExecutionPlan`
(Vec of `ExecutionStep`). Step types: `Sequential`, `ErrorRecovery`,
`Pipe`, `PipeErr`, `ContextAccumulation`. Used by crux-core for
deterministic orchestration.
