# `slash-lib`

`slash-lib` is the high-level execution facade for Slash. It combines the parser-facing types from
`slash-lang`, the orchestration ports and engine from `slash-core`, a command registry, and the
workspace's built-in commands. Applications that want to parse and execute Slash programs should
normally start here.

## Add the dependency

Within this workspace:

```toml
[dependencies]
slash-lib.workspace = true
```

Build the package or run one of its checked-in examples from the workspace root:

```bash
cargo build -p slash-lib
cargo run -p slash-lib --example basic_pipeline
```

## Public API

- `registry::CommandRegistry` registers builtins, accepts custom `SlashCommand` values, resolves
  arguments, validates builder methods, and implements `CommandRunner`.
- `command` re-exports `SlashCommand`, `MethodDef`, `ArgResolver`, `SlenvArgResolver`, and
  `NoopArgResolver` from `slash-core`.
- `executor` re-exports `Executor`, `Execute`, `CommandRunner`, `CommandOutput`, `PipeValue`,
  `Context`, `ExecutionError`, `OutputSink`, and `FsOutputSink`.
- `env` re-exports `SlenvLoader`.
- `parser` re-exports `slash_lang::parser`.
- `builtins` exposes the builtin command types and `all()`.

`CommandRegistry::new` uses `SlenvLoader` for argument resolution. `with_resolver` accepts another
`ArgResolver`, and `register` adds or replaces a command by its normalized name.

## Builtins

| Command          | Accepted method   | Behavior                                                  |
| ---------------- | ----------------- | --------------------------------------------------------- |
| `/echo`          | `.text(value)`    | Emit text, or pass piped input through                    |
| `/read(path)`    | none              | Read file bytes                                           |
| `/write(path)`   | `.append`         | Write piped bytes to a file                               |
| `/exec(command)` | `.verbose`        | Run `sh -c`, capture output, optionally mirror stderr     |
| `/find(pattern)` | `.content(value)` | Match files, optionally report matching lines             |
| `/obfsck`        | `.level(value)`   | Redact text at `minimal`, `standard`, or `paranoid` level |

The registry rejects methods that are not declared by the selected command. `/find` implements
`*`, `**`, and `?` matching internally. `/exec` is the only builtin that starts a subprocess,
and requires the opt-in `exec` feature (default off; the `slash` CLI enables it).

## Example

This is the minimal path exercised by `examples/basic_pipeline.rs` and the registry tests:

```rust
use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, Executor, PipeValue};
use slash_lib::parser::parse;
use slash_lib::registry::CommandRegistry;

let registry = CommandRegistry::new(SlenvLoader::empty());
let executor = Executor::new(registry);
let program = parse("/echo(hello world)")?;
let output = executor.execute(&program);

assert!(matches!(
    output,
    Ok(Some(PipeValue::Bytes(bytes))) if bytes == b"hello world\n"
));
# Ok::<(), slash_lib::parser::errors::ParseError>(())
```

See `examples/custom_command.rs` for implementing `SlashCommand`, `examples/env_resolution.rs` for
variable resolution, and `examples/output_sink.rs` for replacing redirect I/O.

## Features

| Feature  | Default | Effect                                                                  |
| -------- | ------- | ----------------------------------------------------------------------- |
| `obfsck` | yes     | Adds the `/obfsck` builtin through the optional `obfsck-lib` dependency |

Build and test the smaller builtin set with:

```bash
cargo build -p slash-lib --no-default-features
cargo nextest run -p slash-lib --no-default-features
```

## Development and testing

```bash
cargo nextest run -p slash-lib
cargo clippy -p slash-lib --all-targets -- -D warnings
cargo fmt --all -- --check
cargo doc -p slash-lib --no-deps
```

Unit tests cover registry dispatch, method validation, builtins, variable resolution, and feature
gating. `tests/executor_semantics.rs` checks conditional pipelines, byte pipes, and optional-command
context accumulation against a test `CommandRunner`.
