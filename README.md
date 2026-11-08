<!-- cargo-rail-ci badge start -->
[![cargo-rail-ci](https://github.com/89jobrien/slash/actions/workflows/cargo-rail-ci.yml/badge.svg?branch=main&event=push)](https://github.com/89jobrien/slash/actions/workflows/cargo-rail-ci.yml)
<!-- cargo-rail-ci badge end -->

# slash

An AI agent tool orchestration language designed to be embedded in
configuration files (e.g., `settings.json`) and evaluated by a Rust hook
orchestration module.

## Crates

| Crate                             | Description                                                   |
| --------------------------------- | ------------------------------------------------------------- |
| [`slash-lang`](crates/lang)       | Lexer, parser, and AST                                        |
| [`slash-lib`](crates/lib)         | Command registry, executor facade, and 5-6 builtins          |
| [`slash-core`](crates/core)       | Command ports, environment resolution, and execution engine   |
| [`slash-cmd`](crates/cmd)         | CLI binary (`slash`)                                          |
| [`slash-testing`](crates/testing) | Proptest strategies and harness                               |
| [`xtask`](xtask)                  | `cargo xtask` shim that delegates to `taskit`                  |

Optional command outputs use `ExecutionContext` from the
[`slashcrux`](https://crates.io/crates/slashcrux) crate.

## Language Overview

Commands split on ASCII whitespace outside balanced parentheses, with no quoting or escaping.
Variable references (`$KEY`, `${KEY}`) are recognized structurally at lex time but resolved at
execution. Priority is inferred from the **shape** of the command name. Urgency is a trailing
suffix.

### Priority (inferred from casing)

| Token shape                    | Priority |
| ------------------------------ | -------- |
| `ALL_CAPS`                     | Max      |
| `TitleCase`                    | High     |
| `camelCase`                    | Medium   |
| `kebab-case` / plain lowercase | Low      |
| `snake_case`                   | Lowest   |

### Urgency (trailing `!` suffix)

```text
/build!    # Low urgency
/build!!   # Medium urgency
/build!!!  # High urgency
```

### Builder-chain arguments

```text
/deploy.env(prod).region(us-east-1)
```

### Optional commands and pipe context

`/cmd?` marks a command optional. When optional commands are piped together, their outputs accumulate into a `slashcrux::ExecutionContext`, which is serialized to JSON and passed to the first non-optional command.

```text
/fetch? | /validate? | /deploy
```

### Operators

```text
/build && /test          # on success, run /test with /build output as initial input
/build || /fallback      # on failure, run /fallback with /build output as initial input
/generate | /format      # pipe stdout
/build |& /log           # pipe stdout + stderr
/build > out.txt         # redirect output (overwrite)
/build >> out.txt        # redirect output (append)
```

## Builtins

| Command   | Feature            | Description               |
| --------- | ------------------ | ------------------------- |
| `/echo`   | always             | Produce text output       |
| `/read`   | always             | Read file contents        |
| `/write`  | always             | Write piped input to file |
| `/exec`   | always             | Run shell command         |
| `/find`   | always             | Glob-based file search    |
| `/obfsck` | `obfsck` (default) | Redact secrets/PII        |

Build without obfsck: `cargo build -p slash-lib --no-default-features`

Builder methods supported by the bundled commands:

| Command   | Method                    | Purpose                         |
| --------- | ------------------------- | ------------------------------- |
| `/echo`   | `.text(value)`            | Emit method text                |
| `/write`  | `.append`                 | Append instead of overwrite     |
| `/exec`   | `.verbose`                | Forward captured stderr         |
| `/find`   | `.content(value)`         | Filter matching files by text   |
| `/obfsck` | `.level(value)`           | Select minimal/standard/paranoid |

## Usage

Parse a command without executing it:

```rust
use slash_lang::parser::parse;

let program = parse("/Build.target(release) && /test!!")?;
println!("{program:#?}");
```

Run a command through the bundled CLI:

```bash
cargo run -p slash-cmd -- '/echo(hello world)'
cargo run -p slash-cmd -- --redact '/obfsck(sk-example)'
cargo run -p slash-cmd -- --list
cargo run -p slash-cmd -- --ast-json '/Build.target(release)! | /echo'
```

Use `slash --list` to inspect registered commands and their accepted methods. Use
`slash --ast-json <command-string>` to print the parsed AST without resolving variables or
executing commands. Set `SLASH_REDACT=1` or `SLASH_REDACT=true` to redact final execution output
without passing `--redact`.

The language also supports verbosity suffixes: each trailing `+` increases verbosity and each
trailing `-` decreases it. Values saturate at the signed 8-bit range.

## Building

```bash
cargo build --all-targets
cargo nextest run
cargo clippy --all-targets -- -D warnings
```

## Fuzzing

Fuzzing uses `cargo fuzz`, which requires a nightly Rust toolchain for sanitizer
and compiler instrumentation flags. Keep the project default toolchain unchanged
and run fuzz targets by setting `RUSTUP_TOOLCHAIN=nightly` for the command:

```bash
env RUSTUP_TOOLCHAIN=nightly cargo fuzz run fuzz_segment
env RUSTUP_TOOLCHAIN=nightly cargo fuzz run fuzz_lex
env RUSTUP_TOOLCHAIN=nightly cargo fuzz run fuzz_parse
```

Pass libFuzzer's `-max_total_time` option after `--` to limit a run:

```bash
env RUSTUP_TOOLCHAIN=nightly cargo fuzz run fuzz_segment -- -max_total_time=300
```

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.
