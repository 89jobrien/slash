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

## Current state (2026-06-02)

All five workspace crates functional. Recent work: variable expansion
(`$KEY`/`${KEY}`) in lexer/AST, rustqual improvement (44% to 96.5%),
refactoring passes (selective re-exports, naming improvements).
Version: 0.1.0 across all crates. No CI workflows yet (no `.github/`).
