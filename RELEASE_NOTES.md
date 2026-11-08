# Release v0.2.0 — 2026-11-08

## What's New

- `slash --version` (and `-V`) prints the CLI version instead of sending `--version`
  to the parser. `slash --list` and `slash --ast-json` continue to work as before.

## Improvements

- Full rustdoc coverage on parser and core traits (`# Errors` / `# Examples`),
  per-crate guides, and TODO markers for config-host, structured diagnostics,
  and resource limits.
- Removed a 5.2 MB `Example.dmg` artifact accidentally committed in `21457e0`.

## Breaking Changes

None. The published 0.1.0 on crates.io predates the direct parser-to-executor
architecture already on `main`; 0.2.0 brings crates.io in sync with current code.

---

# Release v0.1.0 — 2026-09-21

## What's New

- Slash provides a compact orchestration language for chaining agent tools with pipes,
  success/failure branches, output redirection, optional commands, and builder-style methods.
- Command priority, urgency, verbosity, and test identifiers are inferred directly from command
  syntax, keeping embedded configurations concise.
- Variables such as `$KEY` and `${KEY}` are resolved at execution time from `.slenv`, `.env`,
  dotenvx, or the process environment.
- The bundled CLI can execute workflows, list available commands with `--list`, inspect parsed
  programs without executing them using `--ast-json`, and redact final output with `--redact`.
- Built-in commands cover text output, file reads and writes, shell execution, file discovery,
  and optional secret/PII redaction.

## Improvements

- Optional command outputs accumulate into structured JSON context for the next required command.
- Parser errors identify invalid suffixes, missing operators, malformed arguments, and illegal
  redirection placement.
- Property tests, fuzz targets, coverage enforcement, and Rust 1.88 compatibility checks improve
  confidence across supported command forms.
- The documentation now includes installation, language syntax, execution semantics, built-in
  commands, custom commands, testing, runnable examples, and package-level contributor guides.

## Breaking Changes

### Direct parser-to-executor architecture

The experimental execution-planning and Crux agent APIs have been removed. Programs now flow
directly from `slash_lang::parser::parse` into `slash_core::Executor`, reducing the public surface
and keeping execution semantics in one place.

**Migration**: Replace `ExecutionPlan`, `slash_plan`, or `slash_run` usage with direct parsing and
execution:

```rust
use slash_lib::executor::{Execute, Executor};
use slash_lib::parser::parse;
use slash_lib::registry::CommandRegistry;

let program = parse("/echo(hello)")?;
let executor = Executor::new(CommandRegistry::default());
let output = executor.execute(&program)?;
```
