# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build                                      # build
cargo nextest run                                # run all tests
cargo nextest run <test_name>                    # run a single test (e.g. `splits_on_whitespace_only`)
cargo clippy --all-targets -- -D warnings        # lint
cargo fmt --all -- --check                       # format check
```

## What This Is

A parser and (stub) executor for a compact slash-command language. Commands are embedded in config (e.g.,
`settings.json`) and evaluated by a Rust hook orchestration module.

Key design constraints from the spec:

- Tokenization is ASCII whitespace only — no quoting, no escaping, no variable expansion.
- Priority is inferred from the **shape** of the raw command token (casing/separators), not declared explicitly.
- Urgency (`!`/`!!`/`!!!`) is a trailing suffix token, not a prefix.
- Digits are only allowed in the `/test` command family (`/test3`, `/Test-3`).

## Priority Inference Rules (FR-008)

| Token shape                    | Priority |
| ------------------------------ | -------- |
| `ALL_CAPS`                     | Max      |
| `TitleCase`                    | High     |
| `camelCase`                    | Medium   |
| `kebab-case` / plain lowercase | Low      |
| `snake_case`                   | Lowest   |

Priority is inferred from the **original raw token** before normalization. Normalization (lowercasing, stripping
separators) is only used for command identity/lookup.

## AST Shape

```text
Program
  └── Vec<Pipeline>           -- chained by && / ||
        └── operator: Option<Op>   -- && or || connecting to next pipeline
        └── Vec<Command>
              └── pipe: Option<Op> -- | or |& connecting to next command within pipeline
```

`&&`/`||` are stored on the `Pipeline` that precedes them. `|`/`|&` are stored on the `Command` that precedes
them. Redirection (`>`, `>>`) is stored on the final command in a pipeline only.

## Key Invariants

- A command token must be separated from the previous command by `|` or `|&` — two slash-commands in sequence
  without an operator is a parse error.
- Redirection (`>`, `>>`) closes the pipeline: no further commands are allowed except after `&&`/`||`.
- Urgency prefix (`!`, `!!`, `!!!`) must appear immediately before the first command in a pipeline; placing it
  before the second command in a pipeline is invalid.

## Current Status

The executor (`src/executor/mod.rs`) is a stub that always returns `0`. All tests in `executor_semantics.rs`
are currently inert. Open GitHub issues track the work needed to implement real execution semantics and
architectural improvements (Token enum, Execute trait, ParseError context, etc.).
