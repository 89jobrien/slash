# Testing

Slash combines unit, integration, property, documentation, and fuzz testing.

## Standard Gates

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo check --all-targets
```

`mise run ci` runs formatting, linting, tests, and a build. `cargo xtask check ci --fail-fast`
runs the pipeline declared in `taskit.toml`.

## Test Layers

| Layer        | Location                                      | Focus                       |
| ------------ | --------------------------------------------- | --------------------------- |
| Parser       | `crates/lang/tests/`                          | Grammar, AST, and errors    |
| Core         | `crates/core/src/` test modules               | Environment and sinks       |
| Architecture | `crates/core/tests/architecture.rs`           | Parser/executor boundary    |
| Executor     | `crates/lib/tests/executor_semantics.rs`      | Pipes, gates, context       |
| Registry     | `crates/lib/src/registry.rs`                  | Builtins and variables      |
| Properties   | `crates/testing/tests/proptest_parser.rs`     | Invariants and robustness   |
| Fuzzing      | `fuzz/fuzz_targets/`                          | Lexer and segmenter inputs  |

## Property Profiles

| Profile    | Cases | Maximum shrink iterations | Persistence |
| ---------- | ----: | ------------------------: | ----------- |
| `quick`    |    32 |                       128 | Enabled     |
| default    |   256 |                       512 | Enabled     |
| `thorough` |  2048 |                      2048 | Enabled     |
| `ci`       |   512 |                       512 | Disabled    |

`PROPTEST_CASES` overrides the case count. The checked-in workflows do not explicitly select the
`ci` profile.

```sh
PROPTEST_PROFILE=quick cargo nextest run --package slash-testing
PROPTEST_PROFILE=thorough cargo nextest run --package slash-testing
```

## Fuzzing and Documentation

```sh
env RUSTUP_TOOLCHAIN=nightly cargo fuzz run fuzz_lex --manifest-path fuzz/Cargo.toml
env RUSTUP_TOOLCHAIN=nightly cargo fuzz run fuzz_segment --manifest-path fuzz/Cargo.toml
mdbook build docs
mdbook test docs
cargo doc --workspace --no-deps
```

Hosted CI builds both fuzz targets and smoke-runs each for 30 seconds.
