# `slash-cmd`

`slash-cmd` provides the `slash` binary for parsing and executing Slash command strings. It is the
workspace's command-line composition root: it creates `SlenvLoader`, `CommandRegistry`, and
`Executor`, then writes the final bytes or context JSON to stdout.

## Build and run

Run from the workspace root:

```bash
cargo build -p slash-cmd
cargo run -p slash-cmd -- '/echo(hello world)'
```

The Cargo package is named `slash-cmd`; the produced binary is named `slash`.

## Command line

```text
slash [--redact] <command-string>
slash --list
slash --ast-json <command-string>
```

| Option       | Behavior                                                               |
| ------------ | ---------------------------------------------------------------------- |
| `--list`     | Print registered commands and accepted builder methods, sorted by name |
| `--ast-json` | Print the parsed AST as pretty JSON without executing it               |
| `--redact`   | Redact final execution output with obfsck's standard level             |

`SLASH_REDACT=1` and `SLASH_REDACT=true` also enable final-output redaction. AST JSON is not
redacted because it is returned before command execution and output processing. When `--list` is
present, listing takes precedence over parsing or AST output.

The CLI currently uses a small hand-written argument parser rather than a CLI framework. Invoking
it without a command prints usage to stderr and exits with status 1; there is no dedicated
`--help` branch.

## Examples

Execute a builtin pipeline:

```bash
cargo run -p slash-cmd -- '/echo(hello world) | /exec(cat)'
```

Inspect syntax without running the commands:

```bash
cargo run -p slash-cmd -- --ast-json '/Build.target(release)! | /echo'
```

Discover the builtin method surface:

```bash
cargo run -p slash-cmd -- --list
```

Redact the final output:

```bash
cargo run -p slash-cmd -- --redact '/echo(sk-example)'
SLASH_REDACT=1 cargo run -p slash-cmd -- '/echo(sk-example)'
```

## Execution and errors

Parse errors, command-runner errors, redirect errors, and serialization errors are written to
stderr and exit with status 1. Successful byte output is written directly to stdout. If execution
returns an optional-command `Context`, the CLI writes its JSON representation.

The registry loads `.slenv` and `.env` from the current directory and may fall back to `dotenvx`
and the process environment. The CLI links obfsck directly for final-output redaction, while the
registry's `/obfsck` builtin comes from `slash-lib`'s default feature.

## Features

This crate defines no Cargo features.

## Development and testing

```bash
cargo nextest run -p slash-cmd
cargo clippy -p slash-cmd --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build -p slash-cmd
```

`tests/cli.rs` verifies command listing, AST JSON shape, non-execution in AST mode, mode precedence,
and the separation between AST output and redaction.
