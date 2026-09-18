# Direct Execution

**Status:** Accepted, September 17, 2026

## Decision

`slash_lang::parser::ast::Program` is the single representation used from parsing through
execution. `slash-core` interprets that AST directly and does not expose a separate execution-plan
projection or Crux tracing adapter.

## Context

The removed planning layer converted the AST into `ExecutionPlan` and `ExecutionStep` values, but
the runtime did not consume that projection. Two representations risked preserving new semantics
in the AST while losing them in the plan.

Crux-specific plan, run, and replay APIs also expanded the public surface beyond the original
parser-and-executor role.

## Consequences

- `Program`, `Pipeline`, and `Command` remain authoritative.
- `Executor` handles pipes, conditionals, optional context, and redirection directly.
- `CommandRunner`, `ArgResolver`, `OutputSink`, `Execute`, and `SlashCommand` remain ports.
- `CommandRegistry`, `SlenvLoader`, `FsOutputSink`, and builtins remain adapters.
- The former `plan` and `crux_agent` modules are unavailable.
- A future public release should treat removal of those APIs as breaking.

`slashcrux` remains only because `ExecutionContext` represents optional-chain values. This
decision does not remove or replace that type.

## Guardrail

`crates/core/tests/architecture.rs` rejects Crux, Crux-runtime, and Tokio dependencies and checks
that the retired modules are not exported again.
