# CI Pipeline

Run the full pipeline:

```sh
cargo xtask check ci --fail-fast
```

## Steps

| Step          | Configured taskit command | Gate |
| ------------- | ------------------------- | ---- |
| Self-check    | `self-check`              | Yes  |
| Format        | `fmt --check`             | No   |
| Lint          | `lint`                    | No   |
| Compile tests | `compile-tests`           | No   |
| Test          | `test`                    | No   |
| Dependencies  | `check-deps`              | No   |
| Drift         | `check-protocol-drift`    | No   |

These names come directly from `taskit.toml`. The self-check is the only gate-marked step; the
workflow still passes `--fail-fast` when running the complete pipeline.

## Main CI Workflow

`.github/workflows/ci.yml` runs for pushes to `main`, `staging`, and `release`, and for pull
requests targeting `main`. Its primary job:

1. installs stable Rust with Clippy, rustfmt, and LLVM tools;
2. installs nextest, llvm-cov, cargo-deny, and cargo-machete;
3. installs taskit from its Git repository;
4. currently invokes the legacy `cargo xtask ci --fail-fast` form. Installed taskit versions use
   `cargo xtask check ci --fail-fast`; the workflow requires a separate CI correction.

The workflow also runs these independent gates:

- `coverage` runs `cargo llvm-cov nextest -p slash-lib --fail-under-lines 80`.
- `msrv` checks every workspace target with the declared Rust 1.88 toolchain.
- `fuzz` uses nightly Rust and smoke-runs `fuzz_lex`, `fuzz_segment`, and `fuzz_parse` for 30
  seconds each.

## Targeted CI Workflow

`.github/workflows/cargo-rail-ci.yml` runs on `main` pushes and pull requests. It validates and
synchronizes cargo-rail configuration, checks dependency unification, calculates affected crates,
and runs the `ci` profile only when the plan reports an active build or test surface.

On successful `main` pushes, a final job maintains the cargo-rail badge block in the root README.
That job has content write permission and may commit a documentation-only badge update.

## Local Parity

For a direct toolchain-level check independent of taskit configuration, run:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo build --all-targets
cargo llvm-cov nextest -p slash-lib --fail-under-lines 80
cargo +1.88.0 check --workspace --all-targets --locked
```
