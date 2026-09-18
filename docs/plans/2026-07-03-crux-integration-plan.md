---
status: superseded
superseded_by: ../designs/2026-09-17-remove-crux-planning-design.md
---

# Plan: Crux Integration for Slash

> Superseded on 2026-09-17. Slash retains direct `Program` execution and no
> longer includes Crux integration or an `ExecutionPlan` projection. See the
> [direct execution design](../designs/2026-09-17-remove-crux-planning-design.md).

Date: 2026-07-03

## Goal

Design a Crux-native orchestration layer for Slash that preserves the existing
typed Rust pipeline:

1. parse slash input into `slash_lang::parser::ast::Program`
2. compile `Program` into `slash_core::plan::ExecutionPlan`
3. execute the program through the existing executor interfaces

The plan should add traceable, replayable agent workflow structure without
rewriting Slash's parser or executor around a YAML-first pipeline model.

## Outcome

A future implementation should provide:

- a Rust `#[crux::agent]` entrypoint for end-to-end Slash runs
- step-level trace visibility for parse, plan, execute, and failure handling
- a stable seam for later sub-agents such as review, lint, or explain flows
- optional demo `.crux` pipelines only at the boundary, not as the core runtime

## Why Rust Agents, Not `.crux` First

Slash already has strong typed boundaries in Rust:

- `crates/lang` owns parsing into `Program`
- `crates/core` owns `ExecutionPlan` and execution orchestration
- `crates/lib` re-exports the executor-facing surface used by downstream code

A declarative `.crux` pipeline is a poor fit for the core language runtime
because the critical values are Rust domain types rather than generic JSON
documents. A Rust `#[crux::agent]` design keeps those types intact and wraps
the existing seams with trace and recovery behavior.

Use YAML pipelines later for:

- demos
- external orchestration around the CLI
- smoke workflows that compose existing commands

Do not use YAML as the first implementation vehicle for the parser/executor
core.

## Current Repo Seams

The current workspace already exposes the right integration points:

- `crates/lang/src/parser/mod.rs`
  - `parse(input: &str) -> Result<Program, ParseError>`
- `crates/core/src/plan.rs`
  - `program_to_plan(program: &Program) -> ExecutionPlan`
- `crates/core/src/executor.rs`
  - executor traits and program execution over a parsed `Program`
- `crates/lib/src/lib.rs`
  - facade exports for command, env, executor, and parser

This means Crux should wrap the orchestration path, not replace it.

## Proposed Architecture

### Mode

Rust agent first, with a thin orchestration crate or module added to the
workspace later.

### Primary agent

`SlashRunAgent`

Input:

- raw slash source string
- execution options
- registry/runner configuration

Output:

- parsed `Program`
- derived `ExecutionPlan`
- final execution result
- serialized trace summary for inspection or replay

### Pipeline shape

Use a sequential `pipe` shape at the top level:

1. `parse_input`
2. `compile_plan`
3. `prepare_execution`
4. `execute_program`
5. `summarize_result`

This is mostly deterministic orchestration, so the top-level flow should stay
linear.

### Recommended Crux primitives

- `step`
  - for parse, plan, prepare, execute, summarize
- `delegate`
  - only for optional child work such as explanation, diagnostics, or review
- `join_all`
  - for independent best-effort side work like collecting environment context,
    registry metadata, or post-run artifacts
- `speculate`
  - only where there are truly competing strategies, such as future env loading
    fallbacks or alternate command runners
- `route_on_confidence`
  - avoid for the deterministic parser/executor core; reserve it for
    advisory/classification sub-agents

## Suggested Agent Decomposition

### Agent 1: `SlashParseAgent`

Responsibility:

- call `slash_lang::parser::parse`
- return the `Program`
- map parser failures into trace-aware errors

Why separate:

- isolates syntax failures cleanly
- gives replayable parse traces
- creates a stable seam for future static analysis

### Agent 2: `SlashPlanAgent`

Responsibility:

- transform `Program` into `ExecutionPlan`
- record structural metrics such as pipeline count and operator mix

Why separate:

- planning is already a distinct concept in `slash-core`
- allows future plan inspection tooling without running commands

### Agent 3: `SlashExecuteAgent`

Responsibility:

- prepare runner, registry, and environment inputs
- execute the parsed `Program`
- attach structured failure context

Why separate:

- execution has different failure modes than parsing/planning
- gives a future home for retries, hooks, or budget policies

### Optional Agent 4: `SlashExplainAgent`

Responsibility:

- produce a human-readable explanation of what the run did
- use plan and trace artifacts as input

Why optional:

- useful for CLI UX and debugging
- should not block the core runtime path

## Budget and Failure Strategy

The core Slash runtime is not an open-ended LLM workflow, so budgets should be
conservative and mechanical:

- call budget
  - cap handler/agent invocations per run
- duration budget
  - cap wall-clock execution for the orchestration layer
- no token budget on the core path unless an LLM-backed advisory agent is added

Failure handling:

- parse failure
  - hard fail immediately
- plan failure
  - hard fail immediately
- execution failure
  - propagate with the failing step and command context
- advisory child-agent failure
  - best-effort; should not poison the main execution result unless requested

## File and Crate Direction for Later Implementation

This plan recommends a future implementation in no more than these areas:

- new crate or module for Crux orchestration
  - candidate: `crates/crux` or `crates/core/src/crux.rs`
- `crates/core`
  - adapt `ExecutionPlan` and executor seams into agent-friendly functions
- `crates/cmd`
  - optional CLI entrypoint or flag to run through the Crux agent path
- tests
  - integration tests for trace shape and replay behavior

Do not move parsing logic out of `crates/lang`.
Do not move execution semantics out of `crates/core`.
Do not collapse the existing crate boundaries just to adopt Crux.

## First-Cut File Map

The smallest credible first pass should stay close to the current ownership
boundaries:

- `crates/core`
  - add a Crux wrapper module around `program_to_plan(...)` and executor entry
    points
- `crates/cmd/src/main.rs`
  - optionally add a flag or alternate entry path that runs through the Crux
    wrapper
- integration tests
  - add parity tests that compare classic execution with Crux-wrapped execution

Avoid a new crate in the first cut unless the integration code becomes large
enough that `crates/core` starts mixing too many concerns. The current code
layout suggests `crates/core` is the right place to validate the idea before
extracting anything.

## Implementation Tasks

### Task 1: Introduce a minimal Rust Crux wrapper

Add a small integration surface that can:

- accept raw slash input
- call parse and plan as explicit traced steps
- return typed results without changing parser semantics

### Task 2: Wrap execution as a traced agent

Adapt the executor path so a run records:

- command boundaries
- pipeline boundaries
- redirection and pipe semantics
- failure cause at the exact step

### Task 3: Define trace-facing result types

Add stable output types for:

- parse summary
- plan summary
- execution summary

These should be serialization-friendly without forcing JSON as the internal
domain model.

### Task 4: Add replay-oriented tests

Verify that:

- successful parse/plan/execute runs produce stable step ordering
- parse errors identify the failing stage cleanly
- replay can resume from a saved trace snapshot where supported

### Task 5: Add optional advisory sub-agents later

Only after the core path is stable:

- explanation agent
- review/lint agent
- docs/spec drift checker

These should delegate from the main run agent rather than be entangled with the
deterministic runtime path.

## Rollout Sequence

Implement in this order:

1. add one traced `run` path that wraps parse, plan, and execute
2. prove behavior parity with the current executor
3. expose the path in the CLI behind an explicit flag
4. add trace serialization and replay-oriented tests
5. consider extraction into a dedicated crate only if the wrapper grows

This keeps the blast radius low and makes it easy to abandon or revise the
integration without destabilizing the existing runtime.

## Recommended Non-Goals

Do not do these in the first pass:

- replace the Slash AST with generic JSON
- replace `ExecutionPlan` with a Crux-specific plan model
- make YAML `.crux` files the production runtime for Slash parsing/execution
- introduce confidence routing into deterministic parser logic
- spread Crux concerns across all crates at once

## Testing Strategy

Primary verification should stay aligned with the existing Rust workspace:

- `cargo clippy --all-targets -- -D warnings`
- `cargo nextest run`
- targeted integration tests for trace-producing runs

Additional checks once implemented:

- trace snapshot serialization/deserialization
- replay behavior after partial completion
- parity tests between classic execution and Crux-wrapped execution

## Open Questions

1. Should the Crux wrapper live in a new crate or remain inside `crates/core`?
2. Should the CLI default to the classic executor and expose Crux behind a
   flag first?
3. Which execution artifacts should become part of the trace payload versus
   derived reporting?
4. Does Slash want only run tracing, or also task-registry persistence and
   resumability?

## Recommended First Cut

Build the smallest useful slice:

1. Rust `SlashRunAgent`
2. traced `parse_input` step
3. traced `compile_plan` step
4. traced `execute_program` step
5. parity test proving no behavior drift from the current executor path

That is enough to validate the architecture before adding delegation, replay,
or advisory sub-agents.
