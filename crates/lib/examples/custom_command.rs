//! Demonstrates implementing `SlashCommand` and registering it alongside builtins.
//!
//! Run with: `cargo run -p slash-lib --example custom_command`

use slash_lang::parser::ast::Arg;
use slash_lang::parser::parse;
use slash_lib::command::{MethodDef, NoopArgResolver, SlashCommand};
use slash_lib::executor::{CommandOutput, Execute, ExecutionError, Executor, PipeValue};
use slash_lib::registry::CommandRegistry;

/// A `/greet` command that says hello to its primary arg, with an optional
/// `.loud` method that uppercases the greeting.
struct GreetCommand;

impl SlashCommand for GreetCommand {
    fn name(&self) -> &str {
        "greet"
    }

    fn methods(&self) -> &[MethodDef] {
        // `.loud` is a flag (no value); `.prefix(val)` takes a value.
        static METHODS: &[MethodDef] = &[MethodDef::flag("loud"), MethodDef::with_value("prefix")];
        METHODS
    }

    fn execute(
        &self,
        primary: Option<&str>,
        args: &[Arg],
        _input: Option<&PipeValue>,
    ) -> Result<CommandOutput, ExecutionError> {
        let name = primary.unwrap_or("world");
        let prefix = args
            .iter()
            .find(|a| a.name == "prefix")
            .and_then(|a| a.value.as_ref())
            .map(|segs| {
                segs.iter()
                    .map(|s| match s {
                        slash_lang::parser::segment::Segment::Literal(l) => l.as_str().to_owned(),
                        slash_lang::parser::segment::Segment::VarRef(k) => k.as_str().to_owned(),
                        slash_lang::parser::segment::Segment::PrevOutput => "$^".to_string(),
                    })
                    .collect::<String>()
            })
            .unwrap_or_else(|| "Hello".to_owned());

        let loud = args.iter().any(|a| a.name == "loud");
        let mut greeting = format!("{prefix}, {name}!\n");
        if loud {
            greeting = greeting.to_uppercase();
        }
        Ok(CommandOutput::with_stdout(greeting.into_bytes()))
    }
}

fn main() {
    // Use NoopArgResolver so env resolution is skipped (no .slenv needed).
    let mut registry = CommandRegistry::with_resolver(NoopArgResolver);
    registry.register(Box::new(GreetCommand));

    let executor = Executor::new(registry);

    for src in [
        "/greet(alice)",
        "/greet(bob).loud",
        "/greet(carol).prefix(Hi)",
        "/greet(dave).prefix(Hey).loud",
    ] {
        let prog = parse(src).expect("parse failed");
        let result = executor.execute(&prog).expect("execution failed");
        if let Some(PipeValue::Bytes(b)) = result {
            print!("{src} → {}", String::from_utf8_lossy(&b).trim_end());
            println!();
        }
    }
}
