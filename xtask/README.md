# `xtask`

`xtask` is the workspace's private `cargo xtask` shim. It forwards every argument to the
`taskit` executable so contributors can use the repository's configured quality and maintenance
commands through Cargo.

This package has `publish = false`; it is workspace tooling, not an installable product crate.

## How it works

Running `cargo xtask <arguments>` starts `taskit <arguments>` and returns the same exit code. If
`taskit` is not on `PATH`, the shim runs `cargo install taskit` and retries the original command.
Other process-start failures are reported to stderr and return exit code 1.

The task graph and crate propagation rules consumed by `taskit` live in the workspace-root
`taskit.toml`.

## Usage

Run these commands from the workspace root:

```bash
cargo xtask --help
cargo xtask check ci
cargo xtask check lint
cargo xtask test run
```

Arguments are not interpreted by this crate; supported commands and options are determined by the
installed `taskit` version.

## Source-grounded example

The following invocation exercises the forwarding path in `src/main.rs` and asks `taskit` to print
its own command reference:

```bash
cargo xtask --help
```

## Development

```bash
cargo check -p xtask
cargo clippy -p xtask --all-targets -- -D warnings
cargo test -p xtask
cargo fmt --all -- --check
```

There are currently no crate-specific features or tests. Workspace-wide checks are available with
`cargo xtask check ci` or the standard Cargo commands documented in the root README.
