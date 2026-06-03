# Product Context: slash

## Why it exists

Agent tooling needs a lightweight command language that can be embedded
in JSON config files and evaluated programmatically. Shell languages are
too complex; slash provides a minimal, whitespace-tokenized syntax with
priority inference, urgency markers, and pipe/context semantics designed
for agent orchestration.

## UX principles

- Commands look like slash-commands (`/build`, `/test`, `/deploy`)
- Priority inferred from casing shape, not declared
- Urgency expressed as trailing `!`/`!!`/`!!!`
- Optional commands (`/cmd?`) accumulate context for downstream consumers
- No quoting or escaping -- simplicity over expressiveness
- Builder-chain arguments: `/deploy.env(prod).region(us-east-1)`

## Integration points

- `slashcrux` crate: shared vocabulary types (ExecutionContext, Priority,
  Urgency, StepStatus) between slash and crux
- crux-core consumes `ExecutionPlan` from `program_to_plan()` for
  deterministic orchestration
- CLI binary (`slash-cmd`) for standalone parsing/execution
