# Project Brief: slash

## What

An AI agent tool orchestration language. Commands are embedded in
configuration files (e.g., `settings.json`) and evaluated by a Rust hook
orchestration module. Provides parsing, execution, and planning layers.

## Who

Joseph O'Brien (89jobrien). Personal project, MIT OR Apache-2.0.

## Done criteria

- Stable lexer/parser for the slash command language
- Working executor with pipe, context accumulation, and env resolution
- ExecutionPlan compiler for deterministic orchestration (used by crux)
- CLI binary for standalone use
- Proptest-based fuzzing coverage

## Current state (2026-07-02)

All five workspace crates functional. Recent work: per-command typed method
enums with `TryFrom<&Arg>` for builder-chain args (SCL-014, b55d437), rustqual
score raised to 100% (2624b71), dead-code removal and reduced pub surface
(3b3e9ef), and `AGENTS.md` for Codex CLI support (4e92d2c). CI is now live via
a `taskit`-driven `.github/workflows/ci.yml`. Version: 0.1.0 across all crates
(not yet published to crates.io).
