---
status: done
---

# Slash Command Language Design

## Summary

Define a whitespace-tokenized, slash-prefixed command language with shape-inferred priority, leading `!` urgency, and shell-like operators/pipelines. This design targets simple embedding in configuration (e.g., `settings.json`) and deterministic execution in a Rust hook orchestration module.

## Key Decisions

- **Tokenization**: ASCII whitespace only; no quoting or escaping.
- **Priority**: Inferred from command token shape (ALLCAPS → Max, TitleCase → High, camelCase → Medium, kebab/lowercase → Low, snake_case → Lowest).
- **Urgency**: `!`, `!!`, `!!!` must appear immediately before a command and apply to the next command only.
- **Operators**: `&&`, `||`, `|`, `|&` with shell-like semantics and precedence (pipelines group first).
- **Redirection**: `>` and `>>` allowed only at the end of a pipeline.
- **Digits**: Rejected in command tokens except `/testN` which maps to `test_id`.

## Parsing & Execution Model

Parse tokens into a pipeline-aware AST: commands form pipelines separated by `|`/`|&`, and pipelines chain with `&&`/`||`. Enforce operator placement and redirection rules. Normalize command identity by tokenizing on separators/case boundaries and lowercasing for lookup; infer priority from the raw token shape.

## Spec Reference

See `specs/000-slash-command-language/spec.md` for full requirements, scenarios, and success criteria.
