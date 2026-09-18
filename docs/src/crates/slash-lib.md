# slash-lib

`slash-lib` is the high-level facade. It re-exports selected `slash-core` APIs, exposes the
`slash-lang` parser, provides builtin commands, and dispatches them through `CommandRegistry`.

## Execute a Command

```rust,ignore
use slash_lib::env::SlenvLoader;
use slash_lib::executor::{Execute, Executor};
use slash_lib::parser::parse;
use slash_lib::registry::CommandRegistry;

let registry = CommandRegistry::new(SlenvLoader::empty());
let executor = Executor::new(registry);
let output = executor.execute(&parse("/echo(hello)")?);
assert!(output.is_ok());
```

## Builtins

| Command   | Purpose                              |
| --------- | ------------------------------------ |
| `/echo`   | Emit text or pass through input      |
| `/read`   | Read a file into stdout              |
| `/write`  | Write piped input to a file          |
| `/exec`   | Run `sh -c` and capture output       |
| `/find`   | Find files or matching lines         |
| `/obfsck` | Redact piped or primary text         |

`/obfsck` is enabled by the default `obfsck` feature. Build the crate with
`--no-default-features` to register only the five always-available commands.

Implement `SlashCommand` and call `CommandRegistry::register` to add custom commands.

## Facade Exports

`slash-lib` exposes its own `builtins` and `registry` modules. It also provides narrow facade
modules for selected core APIs:

| Module     | Re-exported role                               |
| ---------- | ---------------------------------------------- |
| `command`  | Command trait, methods, and argument resolvers |
| `env`      | `SlenvLoader`                                  |
| `executor` | Executor types, ports, errors, and pipe values |
| `parser`   | Complete `slash_lang::parser` module           |

Core additions are not automatically exposed. The facade lists each re-export explicitly so
downstream applications see a controlled surface.

## Registry Behavior

Both registry constructors install all builtins enabled at compile time. `CommandRegistry::new`
wraps a `SlenvLoader`; `CommandRegistry::with_resolver` accepts any `ArgResolver`. Before dispatch,
the registry resolves primary and builder arguments and validates each builder method name.

`CommandRegistry::iter` exposes registered handlers in unspecified order. Callers such as the CLI
sort by command name when stable presentation matters.
