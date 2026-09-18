# xtask

The private `xtask` package provides `cargo xtask`. `.cargo/config.toml` defines:

```toml
[alias]
xtask = "run --package xtask --"
```

The shim forwards every argument to `taskit` and exits with the same status. If `taskit` is absent,
it runs `cargo install taskit` and retries once.

```sh
cargo xtask check ci --fail-fast
cargo xtask test coverage --crate-name slash-lib
```

Unlike the five product crates, `xtask` is edition 2024 and has `publish = false`. CI policy lives
in `taskit.toml`, not this package.
