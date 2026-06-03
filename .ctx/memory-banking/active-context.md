# Active Context: slash

## Current focus

No active task. Last session (2026-05-31) completed variable expansion
feature and rustqual improvement loop.

## Recent completed work

- Variable expansion in lexer/AST (`$KEY`, `${KEY}`) — e2bea8c
- Rustqual score: 44.1% to 96.5% — 8ba972b
- Refactoring: selective re-exports, naming improvements (#37-#40)
- Testing gaps closed for variable expansion — ebf500d
- Plan docs marked done — d5c4ab2

## Open questions

- No CI workflows configured yet
- Version still at 0.1.0 across all crates

## Recent decisions

- Variable references are structural tokens (lex-time), resolved at
  execution (not parse-time)
- slash-lib uses selective re-exports from slash-core (not blanket `pub use`)
