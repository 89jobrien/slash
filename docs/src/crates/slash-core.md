# slash-core

`slash-core` contains the execution engine and its ports. It depends on `slash-lang` for the AST
but does not know about bundled commands or the CLI.

## Modules

| Module     | Responsibility                                                          |
| ---------- | ----------------------------------------------------------------------- |
| `command`  | `SlashCommand`, method metadata, and argument-resolution ports          |
| `env`      | Lazy `.slenv`, `.env`, dotenvx, and process-environment resolution      |
| `executor` | Pipes, conditionals, optional context, redirection, and execution ports |

## Execution Ports

- `CommandRunner` dispatches one parsed command.
- `OutputSink` handles truncate and append redirection.
- `Execute` runs a complete `Program`.
- `ArgResolver` converts parsed literal and variable segments into command arguments.

`Executor<R, S>` is generic over a `CommandRunner` and `OutputSink`. `Executor::new` uses the
filesystem-backed `FsOutputSink`; `Executor::with_sink` accepts an alternative.

## Environment Resolution

`SlenvLoader` resolves values in this order:

1. `.slenv`
2. `.env`
3. `dotenvx get`
4. Process environment

`SlenvLoader::resolve` preserves the original unresolved spelling, including braces.
`resolve_segments`, which the registry uses for command arguments, renders an unresolved segment
as `$KEY`; an unresolved `${KEY}` argument therefore reaches a command as `$KEY`.

## Public Types

| Type or trait        | Purpose                                                   |
| -------------------- | --------------------------------------------------------- |
| `MethodDef`          | Describe an accepted builder method                       |
| `SlashCommand`       | Port for one self-contained command                       |
| `ArgResolver`        | Convert parsed segments into strings                      |
| `SlenvLoader`        | Lazy file, dotenvx, and process environment lookup        |
| `PipeValue`          | Bytes or optional-command context flowing through runtime |
| `CommandOutput`      | Stdout, stderr, and soft success from one dispatch        |
| `CommandRunner`      | Dispatch a parsed command                                 |
| `OutputSink`         | Handle output redirection                                 |
| `Execute`            | Run a complete program                                    |
| `Executor`           | Interpret the AST directly                                |

`ExecutionError::Runner` represents dispatch failures; `ExecutionError::Redirect` represents
sink failures. These variants currently carry strings and implement `Debug`, but not `Display` or
`std::error::Error`.

## Architectural Constraint

An architecture test rejects Crux, Crux-runtime, and Tokio dependencies and rejects
reintroduction of the retired `plan` and `crux_agent` modules.
