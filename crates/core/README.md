# `slash-core`

`slash-core` is the workspace-internal orchestration layer for Slash. It defines command and I/O
ports, environment-backed argument resolution, and the executor that applies the parsed AST's
pipeline semantics. Builtins and the composition root live in `slash-lib`; most application code
should depend on that facade instead of constructing `slash-core` directly.

## Workspace dependency

Workspace crates that need the lower-level ports use:

```toml
[dependencies]
slash-core.workspace = true
```

Build the crate from the workspace root:

```bash
cargo build -p slash-core
```

## Modules and key APIs

### `command`

- `SlashCommand` is the port implemented by builtins and custom commands.
- `MethodDef` declares accepted `.flag` and `.method(value)` builder methods.
- `ArgResolver` resolves parsed `Segment` values.
- `SlenvArgResolver` delegates to `SlenvLoader`; `NoopArgResolver` is a pass-through adapter.

### `env`

`SlenvLoader` lazily resolves `$KEY` and `${KEY}` values in this order:

1. `.slenv` in the configured directory.
2. `.env` in the configured directory.
3. `dotenvx get KEY`, when `dotenvx` is available.
4. The process environment.

Unresolved variables remain in the output. `empty`, `from_content`, and `insert_mut` support
isolated setup without environment files. Values that resemble known or high-entropy secrets emit
a warning to stderr.

### `executor`

- `CommandRunner` dispatches one parsed command.
- `Execute` runs a complete `Program`.
- `Executor<R, S>` handles `&&`, `||`, `|`, `|&`, optional command context, and redirection.
- `OutputSink` abstracts `>` and `>>`; `FsOutputSink` writes through `std::fs`.
- `CommandOutput`, `PipeValue`, `Context`, and `ExecutionError` carry execution results.

`Executor::new` uses `FsOutputSink`; `Executor::with_sink` accepts an alternate sink. A runner can
be recovered with `into_runner`, which is useful for assertions in tests.

## Example

This in-memory environment example is taken from `SlenvLoader`'s documented behavior:

```rust
use slash_core::env::SlenvLoader;

let loader = SlenvLoader::from_content("NAME=Slash\n");
assert_eq!(loader.resolve("Hello, $NAME!"), "Hello, Slash!");
```

For a complete executor composition, use `slash-lib::registry::CommandRegistry`; this crate does
not supply a concrete command registry or builtin set.

## Execution semantics

- `&&` runs the next pipeline after success; `||` runs it after failure.
- `|` passes stdout bytes; `|&` combines stdout and stderr.
- Consecutive optional commands run without pipe input and accumulate named JSON context for the
  first following non-optional command.
- `>` truncates and `>>` appends through the configured `OutputSink`.
- A runner error or redirect error stops execution; `CommandOutput::success = false` is a soft
  failure used for conditional branching.

## Features

This crate defines no Cargo features.

## Development and testing

```bash
cargo nextest run -p slash-core
cargo clippy -p slash-core --all-targets -- -D warnings
cargo fmt --all -- --check
cargo doc -p slash-core --no-deps
```

Unit tests cover environment resolution, secret-shape detection, and injected redirect sinks. The
architecture integration test keeps this crate focused on parser and executor concerns and rejects
selected runtime dependencies and removed modules.
