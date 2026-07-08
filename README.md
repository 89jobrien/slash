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
| [`slash-lib`](crates/lib)         | `SlashCommand` trait, `CommandRegistry`, 6 builtins, executor |
| [`slash-core`](crates/core)       | `ExecutionPlan` compiler, orchestration layer                 |
| [`slash-cmd`](crates/cmd)         | CLI binary (`slash`)                                          |
| [`slash-testing`](crates/testing) | Proptest strategies and harness                               |

Shared vocabulary types (`ExecutionContext`, `Priority`, `Urgency`,
`StepStatus`) live in the [`slashcrux`](https://crates.io/crates/slashcrux)
crate.

## Language Overview

Commands are whitespace-tokenized with no quoting or escaping. Variable references (`$KEY`, `${KEY}`) are recognized structurally at lex time but resolved at execution. Priority is inferred from the **shape** of the command token. Urgency is a trailing suffix.

### Priority (inferred from casing)

| Token shape                    | Priority |
| ------------------------------ | -------- |
| `ALL_CAPS`                     | Max      |
| `TitleCase`                    | High     |
| `camelCase`                    | Medium   |
| `kebab-case` / plain lowercase | Low      |
| `snake_case`                   | Lowest   |

### Urgency (trailing `!` suffix)

```
/build!    # Low urgency
/build!!   # Medium urgency
/build!!!  # High urgency
```

### Builder-chain arguments

```
/deploy.env(prod).region(us-east-1)
```

### Optional commands and pipe context

`/cmd?` marks a command optional. When optional commands are piped together, their outputs accumulate into a `Context` object (key = command name, value = `Option<String>`) passed as JSON to the first non-optional command.

```
/fetch? | /validate? | /deploy
```

### Operators

```
/build && /test          # run /test only if /build succeeds
/build || /fallback      # run /fallback only if /build fails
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

## Usage

```rust
use slash_lang::parser::parse;

let program = parse("/Build.target(release) && /test!!")?;
println!("{program:#?}");
```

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
env RUSTUP_TOOLCHAIN=nightly taskit fuzz fuzz_segment
env RUSTUP_TOOLCHAIN=nightly taskit fuzz fuzz_lex
```

Pass `--duration <seconds>` before the target name to change the run length:

```bash
env RUSTUP_TOOLCHAIN=nightly taskit fuzz --duration 300 fuzz_segment
```

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.
