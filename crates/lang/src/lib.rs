//! Parser and abstract syntax tree for the Slash command language.
//!
//! `slash-lang` recognizes command metadata, builder chains, variables, pipes,
//! conditional operators, and output redirection without performing execution or
//! environment resolution. Successful parses produce a serializable
//! [`parser::ast::Program`] consumed by `slash-core`.
//!
//! # Example
//!
//! ```rust
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let program = slash_lang::parser::parse("/read(Cargo.toml) | /write(out.txt)")?;
//! assert_eq!(program.pipelines[0].commands.len(), 2);
//! # Ok(())
//! # }
//! ```

pub mod parser;
