# `slash-testing`

`slash-testing` is a workspace development-support crate for property testing the Slash parser. It
provides the shared proptest runner configuration used by the workspace's randomized parser tests.
It is not an end-user library and does not provide parsing or execution APIs.

## Workspace use

Add it as a development dependency through the workspace dependency table:

```toml
[dev-dependencies]
slash-testing.workspace = true
```

The crate has one public function:

```rust
pub fn config() -> proptest::test_runner::Config
```

Use it in a proptest block:

```rust
use proptest::prelude::*;

proptest! {
    #![proptest_config(slash_testing::config())]

    #[test]
    fn parsing_arbitrary_text_does_not_panic(input in ".*") {
        let _ = slash_lang::parser::parse(&input);
    }
}
```

This pattern is used by `tests/proptest_parser.rs`.

## Profiles and environment variables

`config()` reads `PROPTEST_PROFILE` and selects these source-defined settings:

| Profile | Cases | Maximum shrink iterations | Failure persistence |
| --- | ---: | ---: | --- |
| `quick` | 32 | 128 | `proptest-regressions` |
| unset or unknown | 256 | 512 | `proptest-regressions` |
| `thorough` | 2048 | 2048 | `proptest-regressions` |
| `ci` | 512 | 512 | disabled |

Proptest's standard `PROPTEST_CASES` environment variable overrides the selected case count.

```bash
PROPTEST_PROFILE=quick cargo nextest run -p slash-testing
PROPTEST_PROFILE=thorough cargo nextest run -p slash-testing
PROPTEST_PROFILE=ci cargo nextest run -p slash-testing
PROPTEST_CASES=1000 cargo nextest run -p slash-testing
```

## Coverage

The property suite checks parser and lexer panic freedom, suffix handling, priority inference,
normalization, test IDs, variable segmentation, AST invariants, pipeline structure, and
`ExecutionContext` insertion behavior. Strategies are currently local to the integration test;
they are not exported by the library.

## Features

This crate defines no Cargo features.

## Development and testing

Run commands from the workspace root:

```bash
cargo nextest run -p slash-testing
cargo clippy -p slash-testing --all-targets -- -D warnings
cargo fmt --all -- --check
cargo doc -p slash-testing --no-deps
```
