# System Patterns: slash

## Architecture

Layered crate design with clear dependency flow:

```
slash-lang (lexer/parser/AST)
    |
    v
slash-core (command trait, executor, env, plan compiler)
    |
    v
slash-lib (builtins, registry, selective re-exports from core)
    |
    v
slash-cmd (CLI binary)

slash-testing (proptest strategies, depends on slash-lang)
```

## AST shape

```
Program
  -> Vec<Pipeline>           (chained by && / ||)
       -> operator: Option<Op>
       -> Vec<Command>
            -> pipe: Option<Op>  (| or |&)
```

`&&`/`||` stored on preceding Pipeline. `|`/`|&` stored on preceding
Command. Redirection (`>`, `>>`) on final command only.

## Key patterns

### Priority inference (FR-008)

Priority derived from raw token casing before normalization:
ALL_CAPS=Max, TitleCase=High, camelCase=Medium, kebab/lower=Low,
snake_case=Lowest.

### Optional command context accumulation

`/foo? | /bar? | /baz` — optional commands contribute (name, value)
pairs to an ExecutionContext. First non-optional command receives it
as JSON stdin via `PipeValue::Context`.

### Env resolution (SlenvLoader)

Load order: .slenv > .env > dotenvx encrypted .env > process env.

### Variable expansion

`$KEY` and `${KEY}` recognized structurally at lex time as
`Token::Variable` nodes. Resolved at execution, not parse time.

### Typed builder-chain methods (SCL-014)

Builder-chain arguments (`/find.type(file).name(foo)`) are validated per command
via a command-local method enum implementing `TryFrom<&Arg>`. Each builtin owns
its enum — e.g. `FindMethod` (`crates/lib/src/builtins/find.rs:9`), `WriteMethod`,
`ExecMethod`, `EchoMethod` — so unknown methods fail at conversion with a typed
error instead of stringly-typed dispatch. Adding a method = extending that
command's enum and its `TryFrom` match arm.

### Re-export facade (slash-lib)

slash-lib selectively re-exports from slash-core via facade modules
(`command`, `env`, `executor`). Items added explicitly per change.

### ExecutionPlan (slash-core)

`program_to_plan()` compiles AST to flat `Vec<ExecutionStep>`.
Step types: Sequential, ErrorRecovery, Pipe, PipeErr,
ContextAccumulation. Consumed by crux-core.

### Crux integration (slash_plan / slash_run)

Two public entry-points in `slash-core` bridge the AST to crux:
- `slash_plan(input: &str) -> Result<ExecutionPlan>` — annotated
  `#[crux::agent]`; fully replayable (trace only, no side-effects).
- `slash_run<R: CommandRunner>(input: &str, runner: R) -> Result<Output>`
  — constructs `CruxCtx` manually (cannot use the macro; it executes).
Both call `parse()` then `program_to_plan()` internally, so tracing
covers the full parse + compile path.

## Conventions

- Whitespace-only tokenization, no quoting
- Digits only in `/test` command family
- Urgency is trailing suffix, not prefix
- Two commands without pipe operator = parse error
