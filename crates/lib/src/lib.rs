pub mod builtins;
pub mod registry;

// Module-level re-exports from slash-core, restricted to specific items.
// These facade modules expose only the items used by slash-lib internals and
// downstream crates (slash-cmd). Add items explicitly on each slash-core change.
pub mod command {
    pub use slash_core::command::{
        ArgResolver, MethodDef, NoopArgResolver, SlashCommand, SlenvArgResolver,
    };
}
pub mod env {
    pub use slash_core::env::SlenvLoader;
}
pub mod executor {
    pub use slash_core::executor::{
        CommandOutput, CommandRunner, Context, Execute, ExecutionError, Executor, FsOutputSink,
        OutputSink, PipeValue,
    };
}

pub use slash_lang::parser;
