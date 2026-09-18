# Design: Remove Crux Planning

## Goal

Restore Slash to its original parser-to-executor architecture by removing the
unused `ExecutionPlan` projection and all Crux tracing integration.

## Approved Approach

Remove both Crux and the planning layer, leaving `Program` as the single source
of truth for direct execution.

## Context Map

### Files to remove

| File                                           | Purpose                      | Reason for removal                                          |
| ---------------------------------------------- | ---------------------------- | ----------------------------------------------------------- |
| `crates/core/src/crux_agent.rs`                | Crux plan/run tracing        | Later integration outside the original parser/executor goal |
| `crates/core/src/plan.rs`                      | Lossy AST-to-plan projection | Not consumed by the executor                                |
| `crates/core/tests/crux_agent_integration.rs`  | `slash_plan` tests           | Public API is removed                                       |
| `crates/core/tests/crux_run_integration.rs`    | `slash_run` tests            | Public API is removed                                       |
| `crates/core/tests/crux_replay_integration.rs` | Crux replay tests            | Crux integration is removed                                 |
| `crates/lib/examples/execution_plan.rs`        | Planning example             | Planning API is removed                                     |

### Files to update

| File                                             | Change                                                       |
| ------------------------------------------------ | ------------------------------------------------------------ |
| `crates/core/src/lib.rs`                         | Stop exporting `crux_agent` and `plan`                       |
| `crates/core/Cargo.toml`                         | Remove Crux, Tokio, plan-only Serde, and macro metadata      |
| `Cargo.toml`                                     | Remove workspace Crux and Tokio dependencies                 |
| `Cargo.lock`                                     | Regenerate the dependency graph                              |
| `README.md`                                      | Describe `slash-core` as execution infrastructure            |
| `CLAUDE.md`                                      | Remove planning and Crux guidance                            |
| `AGENTS.md`                                      | Remove planning types and stale planning references          |
| `docs/src/SUMMARY.md`                            | Remove the retired Crux integration plan from published docs |
| `docs/plans/2026-07-03-crux-integration-plan.md` | Mark the historical plan superseded                          |

### Retained coverage

Parser behavior remains covered by `crates/lang/tests/`; runtime behavior
remains covered by `crates/lib/tests/executor_semantics.rs`. Removing plan and
Crux tests does not remove coverage of the actual execution path because
`slash_run` executes `Program` directly rather than consuming `ExecutionPlan`.

## Crate Ownership

- **Owner crate**: `slash-core` retains command ports, environment loading, and
  direct AST execution.
- **Affected crates**: `slash-lib` continues to expose selected `slash-core`
  APIs; `slash-cmd` continues to compose parser, registry, and executor without
  API changes.

## Public API

No new public APIs are introduced.

The following public APIs are removed:

- `slash_core::crux_agent`
- `slash_core::plan`
- `slash_plan`, `SlashPlanAgent`, and `slash_run`
- `ParseSummary`, `PlanSummary`, `PlanResult`, `ExecuteSummary`, and `RunResult`
- `ExecutionPlan`, `ExecutionStep`, and `program_to_plan`

## Data Flow

1. Source: the CLI receives a slash-command string.
2. Parse: `slash_lang::parser::parse` produces `Program`.
3. Resolve: `CommandRegistry` resolves arguments and command implementations.
4. Execute: `Executor` interprets `Program` directly through `CommandRunner` and
   `OutputSink` ports.
5. Sink: the CLI emits bytes or serialized optional-command context.

## Hexagonal Boundaries

- **Ports retained**: `SlashCommand`, `ArgResolver`, `CommandRunner`,
  `Execute`, and `OutputSink` in `slash-core`.
- **Adapters retained**: `CommandRegistry`, `SlenvLoader`, `FsOutputSink`, and
  builtin command implementations.
- **Adapters removed**: Crux trace orchestration around parsing and execution.

## Out of Scope

- Changing parser grammar or executor semantics.
- Removing `slashcrux`; it still supplies `ExecutionContext` used by optional
  command execution.
- Removing AST Serde derives; they remain harmless public capabilities.
- Replacing Crux with another planning or tracing framework.
- Rewriting historical handoff records.

## Risk

- [x] Breaking API changes: all `crux_agent` and `plan` exports are removed.
- [ ] New external dependency: none.
- [ ] Feature flag required: no.
- [x] Semver impact: a future public release should treat this as a breaking
      change despite the current `0.1.0` version.
- [x] Lockfile impact: Crux and Tokio should disappear if no transitive consumer
      remains.
