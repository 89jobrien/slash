# Command Syntax

A Slash program contains one or more slash-prefixed commands. ASCII whitespace separates tokens
unless it appears inside balanced parentheses.

```text
/command(primary).method(value).flag
```

The informal grammar is:

```text
program  := pipeline ( ( "&&" | "||" ) pipeline )*
pipeline := command  ( ( "|"  | "|&" ) command  )* redirect?
redirect := ( ">" | ">>" ) filename
command  := SLASH_TOKEN primary? builder* suffix*
primary  := "(" value ")"
builder  := "." name | "." name "(" value ")"
```

## Primary Arguments

```text
/echo(hello world)
/read(Cargo.toml)
/exec(cargo test)
```

Spaces inside parentheses remain part of the command token. Slash does not interpret quotes, so
quote characters inside a value are ordinary characters rather than delimiters.

## Builder Chains

```text
/build.target(release).jobs(4).lto
```

The parser represents `.target(release)` and `.jobs(4)` as named arguments with values. It
represents `.lto` as a named argument without a value. Parsing does not decide which methods a
command supports; `CommandRegistry` validates method names immediately before dispatch.

`MethodDef::takes_value` records whether a method is a flag or value method. The current registry
uses method names for validation but does not enforce value presence against this metadata.

## Names and Test Identifiers

Command identity is normalized to lowercase and separators are removed. `/someFoo`, `/some-foo`,
and `/some_foo` all normalize to `somefoo`, while their original shapes produce different
priorities.

Digits are rejected except in the `/test` family:

| Input     | Normalized name | `test_id` |
| --------- | --------------- | --------: |
| `/test3`  | `test`          |         3 |
| `/Test-3` | `test`          |         3 |
| `/test_3` | `test`          |         3 |

`/build2` is invalid.

## Deliberate Omissions

Slash has no quoting, escaping, command substitution, background jobs, statement separators,
language-level glob expansion, or arbitrary bare arguments. `/exec` and `/find` expose shell
execution and limited matching as explicit builtin behavior, not parser features.
