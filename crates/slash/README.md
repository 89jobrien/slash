# `slash`

This package provides the `slash` binary for parsing and executing Slash command strings. It is the
workspace's command-line composition root: it creates `SlenvLoader`, `CommandRegistry`, and
`Executor`, then writes the final bytes or context JSON to stdout.

## Build and run

Run from the workspace root:

```bash
cargo build -p slash
cargo run -p slash -- '/echo(hello world)'
```

Installable from crates.io as `cargo install slash` (binary name: `slash`).

## Command line

```text
slash [--redact] [--diagnostics=json] <command-string>
slash --list
slash --ast-json <command-string>
slash --version
slash --help
```

| Option               | Behavior                                                                           |
| -------------------- | ---------------------------------------------------------------------------------- |
| `--list`             | Print registered commands and accepted builder methods, sorted by name             |
| `--ast-json`         | Print the parsed AST as pretty JSON without executing it                           |
| `--diagnostics=json` | On parse/execution error, print a single-line JSON diagnostic to stderr and exit 1 |
| `--redact`           | Redact final execution output with obfsck's standard level                         |
| `--version` / `-V`   | Print the `slash` version and exit                                                 |
| `--help` / `-h`      | Print usage to stdout and exit 0                                                   |

`SLASH_REDACT=1` and `SLASH_REDACT=true` also enable final-output redaction. AST JSON is not
redacted because it is returned before command execution and output processing. When `--list` is
present, listing takes precedence over parsing or AST output.

The CLI currently uses a small hand-written argument parser rather than a CLI framework. Invoking
it without a command prints the same usage text to stderr and exits with status 1; `--help`/`-h`
prints it to stdout and exits 0.

## Examples

Execute a builtin pipeline:

```bash
cargo run -p slash -- '/echo(hello world) | /exec(cat)'
```

Inspect syntax without running the commands:

```bash
cargo run -p slash -- --ast-json '/Build.target(release)! | /echo'
```

Discover the builtin method surface:

```bash
cargo run -p slash -- --list
```

Redact the final output:

```bash
cargo run -p slash -- --redact '/echo(sk-example)'
SLASH_REDACT=1 cargo run -p slash -- '/echo(sk-example)'
```

Get machine-readable parse diagnostics (single-line JSON on stderr, exit 1):

```bash
cargo run -p slash -- --diagnostics=json '/echo(hello) |'
```

## Execution and errors

Parse errors, command-runner errors, redirect errors, and serialization errors are written to
stderr and exit with status 1. With `--diagnostics=json`, parse errors carry `span`/`token` and
execution errors carry the structured error message, each as one JSON object per line. Successful byte output is written directly to stdout. If execution
returns an optional-command `Context`, the CLI writes its JSON representation.

The registry loads `.slenv` and `.env` from the current directory and may fall back to `dotenvx`
and the process environment. The CLI links obfsck directly for final-output redaction, while the
registry's `/obfsck` builtin comes from `slash-lib`'s default feature.

## Features

This crate defines no Cargo features.

## Development and testing

```bash
cargo nextest run -p slash
cargo clippy -p slash --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build -p slash
```

`tests/cli.rs` verifies command listing, usage/help output, AST JSON shape, non-execution in AST
mode, mode precedence, JSON diagnostics, and the separation between AST output and redaction.
