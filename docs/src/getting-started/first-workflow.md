# First Workflow

Run a single command through the workspace CLI:

```sh
cargo run -p slash-cmd -- '/echo(hello from slash)'
```

The command prints:

```text
hello from slash
```

## Build a Pipeline

The `/write` builtin consumes piped input. This workflow writes a temporary file and reads it
back:

```sh
cargo run -p slash-cmd -- '/echo(pipeline data) | /write(/tmp/slash-demo.txt)'
cargo run -p slash-cmd -- '/read(/tmp/slash-demo.txt)'
```

`/echo` adds a newline, so the file contains `pipeline data` followed by a newline.

## Add Conditional Execution

`/exec` reports whether its subprocess succeeded. The executor uses that status for `&&` and
`||` gates:

```sh
cargo run -p slash-cmd -- '/exec(true) && /echo(success)'
cargo run -p slash-cmd -- '/exec(false) || /echo(fallback)'
```

## Parse Without Executing

Use `slash-lang` when an application only needs syntax and AST data:

```rust,ignore
use slash_lang::parser::parse;

let program = parse("/Build.target(release)! | /test")?;
let command = &program.pipelines[0].commands[0];

assert_eq!(command.name, "build");
assert_eq!(command.args[0].name, "target");
```

Continue with [Command Syntax](../language/syntax.md) for the complete language model.
