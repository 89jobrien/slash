# Architecture Overview

Slash separates language parsing from execution and keeps command implementations behind ports.

```text
slash-cmd ---> slash-lib ---> slash-core ---> slash-lang
                  |                              ^
                  +------------------------------+
slash-testing -----------------------------------> slash-lang
slash-testing --dev------------------------------> slash-lib
slash-lang --dev---------------------------------> slash-testing
slash-lib --dev----------------------------------> slash-testing
```

Arrows point from each crate to its dependency. Edges marked `--dev` are development dependencies.

| Crate           | Responsibility                                                       |
| --------------- | -------------------------------------------------------------------- |
| `slash-lang`    | Lexer, parser, AST, normalization, suffix handling, and parse errors |
| `slash-core`    | Command ports, environment resolution, pipe values, execution        |
| `slash-lib`     | Public facade, builtin commands, and `CommandRegistry` dispatch      |
| `slash-cmd`     | CLI composition root and optional final-output redaction             |
| `slash-testing` | Shared proptest profiles and parser property tests                   |
| `xtask`         | Development shim that delegates `cargo xtask` arguments to `taskit`  |

## Execution Flow

1. `slash_lang::parser::parse` converts text into a `Program` containing pipelines and commands.
2. `slash_core::executor::Executor` walks the AST and applies pipes, conditionals, optional
   commands, and redirection.
3. `slash_lib::registry::CommandRegistry` resolves arguments, validates builder methods, and
   dispatches each command to a `SlashCommand` implementation.
4. `slash-cmd` wires the parser, registry, environment loader, executor, and output redaction
   together.

`CommandRunner`, `OutputSink`, and `ArgResolver` are ports. Production adapters provide builtin
dispatch, filesystem redirection, and `.slenv` resolution; tests can inject alternatives.

## Dependency Boundaries

- `slash-lang` has no runtime dependency on the other product crates.
- `slash-core` depends on the AST and on `slashcrux::ExecutionContext`, but not on builtins.
- `slash-lib` adapts core ports to the builtin registry and re-exports selected APIs.
- `slash-cmd` is the composition root; no library crate depends on the CLI.
- `slash-testing` depends on `slash-lang` for reusable parser test support and uses `slash-lib`
  only in its own tests.

The five product crates explicitly use Rust edition 2021. The workspace default and the private
`xtask` shim use edition 2024.

## Ports and Adapters

| Port            | Default adapter        | Boundary                                      |
| --------------- | ---------------------- | --------------------------------------------- |
| `ArgResolver`   | `SlenvArgResolver`      | Parsed segments to runtime strings            |
| `CommandRunner` | `CommandRegistry`       | Parsed commands to command implementations   |
| `OutputSink`    | `FsOutputSink`           | Redirected bytes to a destination             |
| `SlashCommand`  | Builtin command structs | One command invocation to `CommandOutput`     |
| `Execute`       | `Executor`               | Complete `Program` to optional final output   |

This split keeps orchestration independent from files, subprocesses, and application-specific
command sets. Tests use capturing runners and in-memory sinks instead of exercising unrelated I/O.

## Direct Execution

`Program` is the source of truth from parse through execution. The workspace intentionally has no
`ExecutionPlan`, AST-to-plan projection, or Crux trace adapter. This avoids a second, potentially
lossy representation that the runtime does not consume.
