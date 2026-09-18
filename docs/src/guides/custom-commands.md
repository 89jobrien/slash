# Custom Commands

Implement `SlashCommand` and register it with `CommandRegistry`:

```rust,ignore
use slash_lang::parser::ast::Arg;
use slash_lib::command::{MethodDef, SlashCommand};
use slash_lib::executor::{CommandOutput, ExecutionError, PipeValue};

struct Greet;

impl SlashCommand for Greet {
    fn name(&self) -> &str { "greet" }

    fn methods(&self) -> &[MethodDef] {
        static METHODS: [MethodDef; 1] = [MethodDef::flag("loud")];
        &METHODS
    }

    fn execute(
        &self,
        primary: Option<&str>,
        args: &[Arg],
        _input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        let greeting = format!("Hello, {}!\n", primary.unwrap_or("world"));
        let loud = args.iter().any(|arg| arg.name == "loud");
        let output = if loud { greeting.to_uppercase() } else { greeting };
        Ok(CommandOutput::with_stdout(output.into_bytes()))
    }
}
```

`name` returns the registry key without `/`. `methods` declares accepted builder names.
`execute` receives resolved arguments and optional pipe input, then returns output or a hard error.

The registry validates method names but currently does not enforce `MethodDef::takes_value`.
Implementations should validate missing values and invalid combinations themselves.

Use `CommandRegistry::new(SlenvLoader)` for standard environment resolution or
`CommandRegistry::with_resolver` for another policy. `register` replaces an existing command with
the same name, including a builtin.

Implement `CommandRunner` directly for a different dispatch model. Implement `OutputSink` to
replace filesystem redirection. See `crates/lib/examples/custom_command.rs` and
`crates/lib/examples/output_sink.rs` for complete runnable examples.
