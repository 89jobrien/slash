# Examples

Run these examples from the repository root.

## Parser Examples

| Example          | Demonstrates                                      |
| ---------------- | ------------------------------------------------- |
| `parse_basic`    | Name normalization, priority, and suffix metadata |
| `parse_builder`  | Primary values, builder values, and flags         |
| `parse_pipeline` | Pipes, conditionals, redirection, and optionality  |

```sh
cargo run -p slash-lang --example parse_basic
cargo run -p slash-lang --example parse_builder
cargo run -p slash-lang --example parse_pipeline
```

These inspect AST values without executing the named commands.

## Executor Examples

| Example          | Demonstrates                                   |
| ---------------- | ---------------------------------------------- |
| `basic_pipeline` | Builtins, pipelines, and conditionals          |
| `custom_command` | Command implementation and registration       |
| `env_resolution` | In-memory, file-backed, and process variables  |
| `output_sink`    | In-memory redirection through a custom sink    |

```sh
cargo run -p slash-lib --example basic_pipeline
cargo run -p slash-lib --example custom_command
cargo run -p slash-lib --example env_resolution
cargo run -p slash-lib --example output_sink
```

## CLI Recipes

```sh
cargo run -p slash-cmd -- '/read(Cargo.toml)'
cargo run -p slash-cmd -- '/find(crates/**/*.rs).content(TODO)'
cargo run -p slash-cmd -- '/exec(cargo check) > check.log'
cargo run -p slash-cmd -- --redact '/read(application.log)'
cargo run -p slash-cmd -- --list
cargo run -p slash-cmd -- --ast-json '/Build.target(release)!'
```

The CLI does not implement conventional `--help` or `--version` handling. With no command string
it prints usage and exits with status 1.
