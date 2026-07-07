# Active Context: slash

## Current focus

No active task. Latest work (through 2026-06-28) landed typed builder-chain
methods and raised the quality score to 100%. Repo is clean on `main`.

## Recent completed work

- Per-command typed method enums with `TryFrom<&Arg>` (SCL-014) — b55d437
- Rustqual score raised 94.9% → 100.0% — 2624b71
- Dead-code removal and reduced pub surface — 3b3e9ef
- `AGENTS.md` added for Codex CLI agent support — 4e92d2c
- Variable expansion in lexer/AST (`$KEY`, `${KEY}`) — e2bea8c

## Open questions

- Not yet published to crates.io; version still 0.1.0 across all crates
- No integration tests against a real crux-core `ExecutionPlan` consumer

## Recent decisions

- Builder-chain methods are validated per command via a local method enum
  (`TryFrom<&Arg>`), not shared stringly-typed dispatch
- Variable references are structural tokens (lex-time), resolved at execution
- slash-lib uses selective re-exports from slash-core (not blanket `pub use`)
- CI runs through a `taskit` pipeline, not inline cargo steps in the workflow
