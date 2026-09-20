# `slash-lang`

`slash-lang` is the parsing layer for the Slash command language. It tokenizes source text, parses
commands and operators, and returns a serializable abstract syntax tree (AST). It does not resolve
environment variables or execute commands; those responsibilities belong to `slash-core` and
`slash-lib`.

## Add the dependency

Within this workspace, depend on the package through the workspace dependency table:

```toml
[dependencies]
slash-lang.workspace = true
```

Build or run the crate examples from the workspace root:

```bash
cargo build -p slash-lang
cargo run -p slash-lang --example parse_pipeline
```

## Public API

The `parser` module exposes:

- `parse(&str) -> Result<Program, ParseError>` for complete command strings.
- `lexer::lex` and `lexer::Token` for tokenization.
- AST types in `ast`: `Program`, `Pipeline`, `Command`, `Arg`, `Op`, `Priority`, `Urgency`, and
  `Redirection`.
- `segment::segment` and `Segment` for `$KEY` and `${KEY}` references.
- normalization, test-ID, priority, and suffix helpers in `normalize`, `priority`, and `suffixes`.
- `ParseError` variants for malformed operators, redirection, suffixes, chains, digits, and
  variable references.

AST types implement `serde::Serialize` and `serde::Deserialize`. A `Program` contains pipelines
joined by `&&` or `||`; each pipeline contains commands joined by `|` or `|&`. The operator is
stored on the node to its left. Redirection is stored on the final command in a pipeline.

Tokenization splits on ASCII whitespace outside balanced parentheses. Parenthesized content stays
in one token, so `/echo(hello world)` is valid without quoting. The language does not implement
shell quoting or escaping.

## Command metadata

The parser records metadata without acting on it:

| Syntax or shape | AST result |
| --- | --- |
| `ALL_CAPS` | `Priority::Max` |
| `TitleCase` | `Priority::High` |
| `camelCase` | `Priority::Medium` |
| `kebab-case` or lowercase | `Priority::Low` |
| `snake_case` | `Priority::Lowest` |
| `!`, `!!`, `!!!` suffix | Low, medium, or high urgency |
| trailing `+` or `-` | Positive or negative verbosity |
| `?` suffix | Optional command |
| `/test3`, `/Test-3` | Numeric `test_id` |

Digits are rejected outside the `/test` family. Builder chains use `/cmd(value)` for a primary
argument and `.method(value)` or `.flag` for structured arguments.

## Example

This example follows the parser's doctest and integration tests:

```rust
use slash_lang::parser::ast::{Priority, Urgency};
use slash_lang::parser::parse;

let program = parse("/Build.target(release)! | /test")?;
let command = &program.pipelines[0].commands[0];

assert_eq!(command.name, "build");
assert_eq!(command.priority, Priority::High);
assert_eq!(command.urgency, Urgency::Low);
assert_eq!(command.args[0].value_str().as_deref(), Some("release"));
# Ok::<(), slash_lang::parser::errors::ParseError>(())
```

Additional runnable examples are in `examples/parse_basic.rs`, `examples/parse_builder.rs`, and
`examples/parse_pipeline.rs`.

## Features

This crate defines no Cargo features.

## Development and testing

```bash
cargo nextest run -p slash-lang
cargo clippy -p slash-lang --all-targets -- -D warnings
cargo fmt --all -- --check
cargo doc -p slash-lang --no-deps
```

The integration suite covers lexing, AST shape, operators, redirection, builder chains, variables,
normalization, priority, urgency, verbosity, optional commands, and parser errors. Property tests
that exercise this API live in the `slash-testing` crate.
