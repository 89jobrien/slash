# slash-testing

`slash-testing` provides shared proptest runner configuration used by Slash property tests.

```rust,ignore
let config = slash_testing::config();
assert!(config.cases > 0);
```

Select a profile with `PROPTEST_PROFILE`:

| Profile    | Cases | Maximum shrink iterations | Failure persistence |
| ---------- | ----: | ------------------------: | ------------------- |
| `quick`    |    32 |                       128 | Enabled             |
| default    |   256 |                       512 | Enabled             |
| `thorough` |  2048 |                      2048 | Enabled             |
| `ci`       |   512 |                       512 | Disabled            |

`PROPTEST_CASES` overrides the profile's case count using proptest's standard environment
variable.

```sh
PROPTEST_PROFILE=quick cargo nextest run --package slash-testing
PROPTEST_PROFILE=thorough cargo nextest run --package slash-testing
```

## Test Properties

The integration suite exercises suffix stripping, priority inference, name normalization, test
identifiers, valid command generation, malformed syntax, variable segmentation, operator chains,
redirection, AST serialization, and arbitrary Unicode input.

Most generated identifiers are constrained to grammar-safe ASCII so each property tests one
invariant at a time. Separate arbitrary-input properties verify that parser helpers do not panic.

The `ci` profile disables failure persistence for reproducibility. Other profiles write minimized
cases beneath `proptest-regressions` using proptest's source-based persistence.
