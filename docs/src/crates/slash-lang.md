# slash-lang

`slash-lang` owns tokenization, parsing, and the serializable AST. It performs no command
execution or environment lookup.

## Main API

```rust,ignore
use slash_lang::parser::parse;

let program = parse("/Build.target(release)! | /test")?;
assert_eq!(program.pipelines[0].commands[0].name, "build");
```

`parse` returns a `Program`, whose pipelines contain `Command` values. Conditional operators are
stored on pipelines; pipe operators and redirections are stored on commands.

| Module              | Public surface                                                        |
| ------------------- | --------------------------------------------------------------------- |
| `parser::ast`       | `Program`, `Pipeline`, `Command`, `Arg`, operators, priority, urgency |
| `parser::errors`    | Structured `ParseError` variants with token positions                 |
| `parser::lexer`     | `lex` and classified `Token` values                                   |
| `parser::segment`   | Literal and variable-reference segments                               |
| `parser::normalize` | Command-name normalization and `/testN` parsing                       |
| `parser::priority`  | Shape-based priority inference                                        |
| `parser::suffixes`  | Optional, urgency, and verbosity suffix parsing                       |

Input splits on ASCII whitespace outside balanced parentheses. Quoting and escaping are not
supported. `$KEY` and `${KEY}` references remain structured until execution.

## AST Shape

`Program` owns a list of `Pipeline` values. Each pipeline owns commands and stores the `&&` or
`||` operator that connects it to the next pipeline. Each command stores its outgoing `|` or `|&`
operator and optional redirection.

`Command` preserves both `raw` source text and normalized fields: primary and builder arguments,
priority, urgency, verbosity, optionality, `/test` identifiers, pipes, and redirection.

AST types derive `Serialize` and `Deserialize`, so applications can persist or inspect parsed
programs without introducing another representation.

## Validation

The parser rejects misplaced operators, adjacent commands, unsupported digits, malformed builder
chains, invalid suffix combinations, and redirection followed by another pipe command. It returns
an empty `Program` for empty or whitespace-only input.

Parser behavior is covered by focused integration tests under `crates/lang/tests/` and broader
properties in `crates/testing/tests/proptest_parser.rs`.
