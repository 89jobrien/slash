# Configuration

Slash uses several configuration files, each with a separate responsibility.

| File                      | Purpose                                                             |
| ------------------------- | ------------------------------------------------------------------- |
| `Cargo.toml`              | Workspace members, shared dependencies, and minimum Rust version    |
| `.cargo/config.toml`      | `cargo xtask` alias                                                  |
| `mise.toml`               | Local Rust toolchain and development tasks                          |
| `taskit.toml`             | Crate propagation, protocol drift, coverage, CI steps, and git flow |
| `taskit-protocol.lock`    | Recorded hashes for tracked public contract surfaces                |
| `.github/workflows/*.yml` | Hosted CI jobs and triggers                                         |

## taskit.toml

### Sections

| Section       | Purpose                                     |
| ------------- | ------------------------------------------- |
| `[workspace]` | Crate list, propagation rules, offline skip |
| `[protocol]`  | Contract surface drift detection            |
| `[coverage]`  | Coverage enforcement                        |
| `[ci]`        | Pipeline steps                              |
| `[flow]`      | Optional git branching overrides            |

Run the configured taskit pipeline through the workspace shim:

```sh
cargo xtask check ci --fail-fast
```

The shim installs `taskit` with `cargo install taskit` when it is not already available.

### Workspace Propagation

Taskit tracks the five product crates and expands affected work across these dependency edges:

| Changed source  | Additional dependents                         |
| --------------- | --------------------------------------------- |
| `slash-core`    | `slash-lib`                                   |
| `slash-lang`    | `slash-testing`, `slash-lib`, `slash-core`    |
| `slash-lib`     | `slash-testing`, `slash-cmd`                  |
| `slash-testing` | `slash-lang`, `slash-lib`, `slash-core`       |

### Protocol and Coverage

`taskit-protocol.lock` records hashes for `crates/core/src/command.rs` and
`crates/core/src/executor.rs`. Run the protocol drift check after intentionally changing either
contract surface.

Coverage is configured for `slash-lib` with an 80 percent threshold.

```sh
cargo xtask protocol drift
cargo xtask test coverage --crate-name slash-lib
```

Use `cargo xtask protocol drift --update` only after reviewing and accepting an intentional
contract change.

### Flow Defaults

The optional `[flow]` section is commented out, so taskit uses `main` as stable, `staging` for
work, and `release` for publishing.

## Cargo and Mise

The root manifest sets workspace dependency versions, Rust 1.88 as the minimum supported version,
and edition 2024 as the workspace default. The five product manifests explicitly select edition
2021; `xtask` uses the workspace-era edition 2024 configuration.

`mise.toml` selects Rust 1.94 and provides `check`, `build`, `test`, `lint`, `format-check`, and
`ci` tasks. Run the complete local task group with:

```sh
mise run ci
```

## Dependency Policy

`deny.toml` allows the project's accepted open-source licenses, warns on multiple dependency
versions, allows wildcard requirements, and warns on unknown registries or Git sources.
