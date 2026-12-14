# Feature Specification: Slash Command Language

## Overview

Introduce a compact, shell-inspired command language for slash-prefixed commands that can be
embedded in configuration (e.g., `settings.json`) and used consistently across a Rust hook
orchestration module and external CLI tooling. Commands are split on ASCII whitespace outside
balanced parentheses, with no quoting or escaping. Priority is inferred from the casing/shape of
the command token itself. Urgency is inferred from trailing `!` suffixes. Multi-command strings
require explicit logical operators (`&&`, `||`, `|`, `|&`) with the semantics defined below.

**Goals**:

- Allow compact command strings such as `/someFoo(target).bar(value)`.
- Infer priority from command-name shape (case/format), without explicit priority directives.
- Support basic operator chaining and pipelines with predictable semantics.

**Non-goals**:

- No shell-style quoting, escaping, glob expansion, or command substitution.
- Variable references are limited to `$KEY` and `${KEY}` and are resolved at execution time.
- No numeric priority levels.

## User Scenarios & Testing

## User Story 1 - Basic command invocation (Priority: P1)

As a user, I want to run a slash command with primary and builder-chain arguments so that I can
embed it in configuration.

**Why this priority**: Core usage for `settings.json` and hooks.

**Independent Test**: Parse a single command and validate name, args, priority, urgency.

**Acceptance Scenarios**:

1. **Given** `/build.flag(value)` **When** parsed **Then** it yields one command named `build`,
   one builder argument named `flag`, and priority `Low`.
2. **Given** `/someFoo(arg1).mode(arg2)` **When** parsed **Then** it yields one command named
   `somefoo`, primary value `arg1`, builder argument `mode=arg2`, and priority `Medium`.

## User Story 2 - Priority inferred from command shape (Priority: P1)

As a user, I want priority inferred from case/shape so that I don’t need a separate priority directive.

**Why this priority**: Keeps syntax compact and consistent.

**Independent Test**: Validate mapping from casing/shape to priority.

**Acceptance Scenarios**:

1. **Given** `/MAX_PRIORITY` **When** parsed **Then** priority is `Max`.
2. **Given** `/HighPriority` **When** parsed **Then** priority is `High`.
3. **Given** `/medPriority` **When** parsed **Then** priority is `Medium`.
4. **Given** `/low-priority` **When** parsed **Then** priority is `Low`.
5. **Given** `/snake_objects` **When** parsed **Then** priority is `Lowest`.
6. **Given** `/build` **When** parsed **Then** priority is `Low`.

## User Story 3 - Urgency markers (Priority: P1)

As a user, I want urgency to be inferred from trailing `!` so I can quickly mark a command as urgent.

**Why this priority**: Enables quick, consistent urgency signaling.

**Independent Test**: Validate `!` count mapping and placement rules.

**Acceptance Scenarios**:

1. **Given** `/build!` **When** parsed **Then** urgency is `Low`.
2. **Given** `/build!!` **When** parsed **Then** urgency is `Medium`.
3. **Given** `/build!!!` **When** parsed **Then** urgency is `High`.
4. **Given** `! /build` **When** parsed **Then** it is rejected as invalid.
5. **Given** `!/build` **When** parsed **Then** it is rejected as invalid.
6. **Given** `!/build!` **When** parsed **Then** it is rejected as invalid.

## User Story 4 - Operators and pipelines (Priority: P1)

As a user, I want to chain commands with `&&`, `||`, `|`, and `|&` so I can build simple workflows.

**Why this priority**: Enables practical multi-step orchestration.

**Independent Test**: Validate parsing and evaluation order of operators and pipelines.

**Acceptance Scenarios**:

1. **Given** `/a && /b` **When** executed **Then** `/b` runs only if `/a` succeeds and receives
   `/a` output as its initial input.
2. **Given** `/a || /b` **When** executed **Then** `/b` runs only if `/a` fails and receives `/a`
   output as its initial input.
3. **Given** `/a | /b` **When** executed **Then** stdout of `/a` is piped to stdin of `/b`.
4. **Given** `/a |& /b` **When** executed **Then** stdout+stderr of `/a` are piped to stdin of `/b`.

## User Story 5 - Output redirection (Priority: P2)

As a user, I want to redirect output with `>` and `>>` so I can write command output to files.

**Why this priority**: Common CLI need; controlled scope.

**Independent Test**: Validate redirection binding and file mode.

**Acceptance Scenarios**:

1. **Given** `/build > out.txt` **When** executed **Then** stdout is written to `out.txt` (overwrite).
2. **Given** `/build >> out.txt` **When** executed **Then** stdout is appended to `out.txt`.
3. **Given** `/a > out | /b` **When** parsed **Then** it is rejected as invalid (redirection only at pipeline end).

## User Story 6 - Numeric suffix only for `/test` (Priority: P2)

As a user, I want numeric suffixes only on `/test` so other commands stay clean.

**Why this priority**: Keeps language simple while supporting test variants.

**Independent Test**: Validate numeric suffix acceptance for `/test` and rejection elsewhere.

**Acceptance Scenarios**:

1. **Given** `/test3` **When** parsed **Then** it yields `test` with `test_id = 3`.
2. **Given** `/Test-3` **When** parsed **Then** it yields `test` with `test_id = 3`.
3. **Given** `/build2` **When** parsed **Then** it is rejected as invalid.

## Requirements

### Functional Requirements

- **FR-001**: Split input on ASCII whitespace outside balanced parentheses; no quoting or escaping.
- **FR-002**: Commands are slash-prefixed tokens. Primary arguments use `/cmd(value)` and
  builder arguments use `/cmd.method(value)` or `/cmd.flag`.
- **FR-003**: Multi-command strings require explicit operators between commands.
- **FR-004**: Support operators `&&`, `||`, `|`, and `|&` with deterministic Slash semantics.
- **FR-005**: Pipeline grouping has precedence over `&&`/`||` (left-associative chaining of pipelines).
- **FR-006**: Support output redirection `>` (overwrite) and `>>` (append); redirection is only valid at the end of a pipeline.
- **FR-007**: Urgency markers are trailing command suffixes; count of `!` is mapped to urgency
  (1-3). Standalone and leading markers are invalid.
- **FR-008**: Infer priority from command shape:
  - ALLCAPS → Max
  - TitleCase → High
  - camelCase → Medium
  - kebab-case or plain lowercase → Low
  - snake_case → Lowest
- **FR-009**: Reject digits in command names except for the `/test` family, which permits numeric
  suffixes. Digits remain valid in primary and builder argument values.
- **FR-010**: Normalize command identity by lowercasing and removing separators; priority is
  inferred from the original token shape.
- **FR-011**: Errors must be explicit and point to the offending token by byte span (invalid `!` placement, missing operator, invalid digits, redirection misuse, empty program/name, trailing operator). The CLI `--diagnostics=json` flag emits machine-readable parse diagnostics (`span`, `token`, `message`) and execution diagnostics (`message`) as single-line JSON on stderr.
- **FR-012**: Parsing enforces resource limits (`ParseLimits` defaults: 65536 source bytes, 4096 tokens, 256 pipelines, 256 commands per pipeline, 64 paren depth). Exceeding a limit is a `LimitExceeded` parse error naming the limit kind; `parse_with_limits` accepts custom bounds.
- **FR-013**: Pipeline success uses pipefail semantics: a pipeline succeeds only if every non-optional command succeeds. Optional (`?`) command failures never fail a pipeline; they capture-and-continue, and a trailing optional chain with no terminal command yields its accumulated context as the pipeline output. This amends FR-004/FR-005 gating examples accordingly.

### Non-Functional Requirements

- **NFR-001**: Parsing should be linear in token count.
- **NFR-002**: Parsing and execution behavior should be deterministic.
- **NFR-003**: Error messages must be stable and programmatically actionable.

## Architecture / Design

- **Parser**:
  - Lex into tokens by whitespace.
  - Recognize operators (`&&`, `||`, `|`, `|&`) and redirection (`>`, `>>`).
  - Build a pipeline-aware AST: `Pipeline` nodes chained by `&&`/`||`.
  - Enforce that commands are separated by operators (no adjacent commands).
  - Enforce redirection only at the end of a pipeline.
- **Priority detection**:
  - Inspect the command name after suffix and builder parsing but before normalization.
  - Assign priority per FR-008.
- **Urgency detection**:
  - Only accept `!`, `!!`, `!!!` immediately after a command token.
- **Command identity**:
  - Normalize tokens by removing `_`, `-`, `.`, and `/`, then lowercasing ASCII uppercase letters.
  - Use the resulting string for canonical lookup (e.g., `someFoo`, `some-foo` -> `somefoo`).
- **Execution**:
  - `&&` runs the right side only when `CommandOutput.success` is true.
  - `||` runs the right side only when `CommandOutput.success` is false.
  - A conditional branch that runs receives the previous pipeline output as its initial input.
  - `|` pipes stdout; `|&` pipes stdout+stderr.
  - Pipeline success is the AND of its non-optional commands (pipefail); optional failures do not affect it (FR-013).
  - Redirection attaches to final command in pipeline only; `$VAR` references in the target are resolved before writing.
  - Command priority/urgency/verbosity/test IDs are exposed to hosts via the `MetadataPolicy` port; the executor does not act on them.

## Success Criteria

- **SC-001**: All priority mapping tests pass for each command shape.
- **SC-002**: Urgency parsing rejects invalid placement and accepts `!`/`!!`/`!!!`.
- **SC-003**: Operator precedence and pipeline behavior match defined semantics.
- **SC-004**: Redirection only valid at pipeline end, with correct overwrite/append behavior.
- **SC-005**: `/testN` is accepted and digits in other command names are rejected.

## Risks & Open Questions

- Are there additional operators that must be supported (e.g., `;`, `&`)?
- Should stderr piping (`|&`) also imply stderr capture for redirection?
- Should there be a maximum pipeline length or token count for safety?

## Implementation Status

The parser, AST, executor, redirection, variable resolution, and validation rules described here
are implemented in `crates/lang` and `crates/core`. Unit, integration, property, and fuzz tests
cover the language and execution semantics.
