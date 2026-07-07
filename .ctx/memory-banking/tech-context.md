# Tech Context: slash

## Stack

- Language: Rust, edition 2024, MSRV 1.85
- Build: cargo workspace, 5 crates + `xtask` (fuzz excluded from workspace)
- Testing: cargo nextest, proptest for fuzzing
- External dep: `slashcrux` crate (shared types with crux)
- Optional dep: `obfsck` (feature-gated builtin, default on)

## Workspace crates

| Crate           | Path             | Role                                     |
| --------------- | ---------------- | ---------------------------------------- |
| `slash-lang`    | `crates/lang`    | Lexer, parser, AST                       |
| `slash-lib`     | `crates/lib`     | Executor, builtins, registry, re-exports |
| `slash-core`    | `crates/core`    | ExecutionPlan compiler, command/env/exec |
| `slash-cmd`     | `crates/cmd`     | CLI binary                               |
| `slash-testing` | `crates/testing` | Proptest strategies                      |

## Key dependencies

- `proptest = "1"` (workspace)
- `thiserror = "2"` (workspace)
- `slashcrux` (external, crates.io)

## Build commands

```bash
cargo build --all-targets
cargo nextest run
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

## CI & quality tooling

- CI: `.github/workflows/ci.yml` — a `taskit`-driven pipeline (see `taskit.toml`,
  `Cruxfile`) rather than inline cargo steps
- Quality gate: `rustqual.toml` + `.ctx/rustqual-baseline.json` (score at 100%)
- Supply chain: `deny.toml` for `cargo deny`
- Agent support: `AGENTS.md` (Codex CLI), `CLAUDE.md` (Claude Code)
- Docs: mdBook under `docs/` (`docs/book.toml`, `docs/src/`)

## Constraints

- `obfsck` builtin behind feature flag (default on); build without it via
  `cargo build -p slash-lib --no-default-features`
- No quoting/escaping in tokenizer — ASCII whitespace only
- `.ctx/` is gitignored — memory bank and baselines are local-only
- `.taskit-cache/` and `.xtask-cache/` are build caches — keep out of git
- Pre-push hook skips `cargo llvm-cov` when Homebrew Rust is active
  (Homebrew toolchain lacks `llvm-profdata`); CI enforces coverage threshold
