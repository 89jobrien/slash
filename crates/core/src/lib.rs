//! Execution primitives for the Slash command language.
//!
//! This crate owns the runtime contracts beneath the higher-level `slash-lib`
//! facade:
//!
//! - [`command`] defines command handlers and argument-resolution ports.
//! - [`mod@env`] resolves `$KEY` and `${KEY}` references from layered environment
//!   sources.
//! - [`executor`] walks parsed programs, applies pipe and conditional semantics,
//!   accumulates optional-command context, and handles redirection.
//!
//! Infrastructure remains injectable through `CommandRunner`, `ArgResolver`, and
//! `OutputSink`, allowing callers to replace process, environment, and filesystem
//! behavior without changing orchestration logic.

pub mod command;
pub mod env;
pub mod executor;
