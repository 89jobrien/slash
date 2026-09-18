# Installation

Slash currently builds from the workspace source. It requires Rust 1.88 or newer; `mise.toml`
selects Rust 1.94 for local development.

## Build the Workspace

```sh
git clone https://github.com/89jobrien/slash.git
cd slash
cargo build --all-targets
```

The CLI binary is named `slash` and belongs to the `slash-cmd` package:

```sh
cargo run -p slash-cmd -- '/echo(hello)'
```

Commands should be quoted when entered through a shell. Otherwise the shell may consume `|`,
`|&`, `&&`, `||`, `>`, or `>>` before Slash receives them.

## Development Tools

| Tool             | Purpose                                      |
| ---------------- | -------------------------------------------- |
| `cargo-nextest`  | Run the test suite                           |
| `cargo-deny`     | Check advisories, licenses, and dependencies |
| `cargo-machete`  | Find unused dependencies                     |
| `cargo-llvm-cov` | Measure coverage                             |
| `cargo-fuzz`     | Build and run fuzz targets                   |
| `mdbook`         | Build this documentation                     |
| `taskit`         | Run workspace automation through `xtask`     |

`cargo xtask <args>` runs the workspace `xtask` package. The shim forwards arguments to `taskit`
and attempts `cargo install taskit` when the binary is absent.

## Feature Selection

`slash-lib` enables its `obfsck` feature by default. Build its five always-available builtins
without the redaction dependency with:

```sh
cargo build -p slash-lib --no-default-features
```
