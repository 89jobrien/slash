pub mod builtins;
// TODO(#38): re-exports auto-expose new slash-core items in slash-lib's public API — audit on
// slash-core changes to avoid unintentional API surface growth
pub use slash_core::command;
pub use slash_core::env;
pub use slash_core::executor;
pub mod registry;

pub use slash_lang::parser;
