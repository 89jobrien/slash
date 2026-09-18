# Language Specification

This is the compact reference for the implemented language. The detailed feature specification
remains at `docs/specs/000-slash-command-language/spec.md` in the repository.

## Lexical Rules

1. Split on ASCII whitespace at parenthesis depth zero.
2. Keep whitespace inside balanced parentheses in one token.
3. Classify exact operators: `|`, `|&`, `&&`, `||`, `>`, and `>>`.
4. Classify slash-prefixed tokens as commands.
5. Segment `$KEY` and `${KEY}` references structurally.
6. Treat remaining input as bare words.

There is no quote or escape syntax. Builder parsing rejects malformed chains after lexing.

## Program Grammar

```text
program  := pipeline ( ( "&&" | "||" ) pipeline )*
pipeline := command ( ( "|" | "|&" ) command )* redirect?
redirect := ( ">" | ">>" ) target
```

Empty input is valid and produces a `Program` with no pipelines. Bare words cannot act as
commands, and adjacent commands require an operator.

## Command Grammar

```text
command := "/" name primary? builder* optional? verbosity? urgency?
primary := "(" value ")"
builder := "." method | "." method "(" value ")"
```

Suffixes appear from inner to outer as `?`, repeated `+` or `-`, then one to three `!`. Primary
and builder values may contain variable segments.

Names normalize by removing `/`, `_`, `-`, and `.`, then lowercasing ASCII uppercase letters.
Digits are valid only in the `/test` family and populate `Command::test_id`.

## Runtime Rules

- Pipelines execute commands from left to right.
- `|` passes stdout; `|&` passes stdout followed by stderr.
- `&&` and `||` gate the next pipeline using `CommandOutput::success`.
- `>` replaces a destination; `>>` appends to it.
- Redirection clears returned pipeline output.
- Optional commands accumulate named UTF-8 output for a terminal non-optional command.
- Runner or sink errors abort execution.

## Metadata Rules

| Raw shape                     | Priority |
| ----------------------------- | -------- |
| All uppercase                 | Max      |
| Starts uppercase              | High     |
| Contains later uppercase      | Medium   |
| Contains dash or is lowercase | Low      |
| Contains underscore           | Lowest   |

All-uppercase detection takes precedence. Otherwise underscore precedes dash, followed by case
analysis.

## Non-Goals

The language does not perform shell quoting, escaping, command substitution, glob expansion, or
background execution. Commands may explicitly provide subprocess or file-matching capabilities.
