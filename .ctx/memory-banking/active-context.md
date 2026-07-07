# Active Context: slash

## Current focus

No active task. Latest work (through 2026-07-06) completed Crux integration
(Tasks 1–4) and committed all pending infra files. `main` is clean, pushed to
origin.

## Recent completed work

- **Session 16** — Committed and pushed all pending untracked files: CI
  workflow (`.github/workflows/ci.yml`), `xtask/`, `deny.toml`, `Cruxfile`,
  `taskit.toml`, mdBook docs (`docs/book.toml`, `docs/src/`), `.cargo/config.toml`,
  `.githooks/`. Fixed `ChainParts` exhaustive field init in `chain.rs`. Fixed
  pre-push hook to skip `cargo llvm-cov` when Homebrew Rust lacks `llvm-profdata`
  (1cfb2e5).
- **Session 15** — Crux integration Tasks 1–4: `slash_plan` agent
  (`parse + compile_plan`, `#[crux::agent]`, fully replayable), `slash_run`
  orchestrator (`parse + compile_plan + execute`, generic over `CommandRunner`),
  serde derives on all AST types, 17 new integration tests (332a9d2, 60bdeab).
- Per-command typed method enums with `TryFrom<&Arg>` (SCL-014) — b55d437
- Rustqual score raised 94.9% → 100.0% — 2624b71

## Open questions

- Not yet published to crates.io; version still 0.1.0 across all crates
- The `.taskit-cache/` and `.xtask-cache/` directories should be added to
  `.gitignore` if not already

## Recent decisions

- Pre-push coverage check skipped locally when Homebrew Rust is active;
  CI enforces the 80% threshold on a rustup toolchain
- Crux tracing uses `#[crux::agent]` macro on `slash_plan`; `slash_run`
  manually constructs `CruxCtx` (no macro — it runs the executor side-effect)
- `ChainParts` uses exhaustive field init rather than `..Default::default()`
  to make new-field additions a compile error
