//! High-level facade for parsing and executing Slash command programs.
//!
//! This crate combines the `slash-lang` parser with `slash-core` execution ports,
//! a [`registry::CommandRegistry`], and the default built-in commands. Applications
//! can use the defaults directly or register additional `SlashCommand`
//! implementations while retaining the same pipeline and conditional semantics.
//!
//! # Parsing a program
//!
//! ```rust
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let program = slash_lib::parser::parse("/echo(hello)")?;
//! assert_eq!(program.pipelines[0].commands[0].name, "echo");
//! # Ok(())
//! # }
//! ```

pub mod builtins;
pub mod config;
pub mod registry;

// Module-level re-exports from slash-core, restricted to specific items.
// These facade modules expose only the items used by slash-lib internals and
// downstream crates (slash-cmd). Add items explicitly on each slash-core change.
pub mod command {
    pub use slash_core::command::{
        ArgResolver, MethodDef, NoopArgResolver, PrevOutputResolver, SlashCommand, SlenvArgResolver,
    };
}
pub mod env {
    pub use slash_core::env::SlenvLoader;
}
pub mod executor {
    pub use slash_core::executor::{
        CommandOutput, CommandRunner, Context, Execute, ExecutionError, Executor, FsOutputSink,
        OutputSink, PipeValue, WorkflowRunner,
    };
}

pub use slash_lang::parser;
