# Design: Harden-then-Host Slash Language Evolution

## Goal

Make Slash programs fail loudly and locatably instead of silently, then make the
language hostable by agent/hook embedders, then add three small syntax extensions.

Slash programs are also the replacement for heredocs and long shell pipelines
in CI/infra files: structured, observable, and locally testable in place of
inline bash. New capability arrives as structured builtins or host-declared,
policy-checked externals — never as composition through an inline shell string
(see Amendment 2026-12-14 below).

## Approved Approach

"Harden-then-Host" (A→C, cherry-pick B): A hardens parser/executor semantics with
no new syntax, C adds config host + runtime ports + capability sandbox, B adds
only `;`, comments, whitespace-optional operators, and `${VAR:-default}`.
Approved in brainstorm 2026-12-10, sections 1–3 approved individually.

Delivery is three sequential milestones, each its own implementation plan:
**A** (`slash-lang`, `slash-core`, `slash-lib`), **C** (`slash-core`, `slash-lib`,
`slash` CLI), **B** (`slash-lang`, `slash-core`). No milestone spans more than
3 crates. B depends on A's spans/limits and C's `EnvPort`-adjacent resolver work.

## Context Map

### Files to modify

| File                                            | Milestone | Change                                                                        |
| ----------------------------------------------- | --------- | ----------------------------------------------------------------------------- |
| `crates/lang/src/parser/lexer.rs`               | A, B      | retain spans; B: scanner rewrite (operators, `;`, comments)                   |
| `crates/lang/src/parser/mod.rs`                 | A, B      | limits, strictness (empty/trailing), span offsetting; B: `Seq`                |
| `crates/lang/src/parser/errors.rs`              | A         | `position` → `span`, new variants                                             |
| `crates/lang/src/parser/span.rs`                | A         | new module: `Span`, `line_col`                                                |
| `crates/lang/src/parser/ast.rs`                 | A, B      | `Command.span`; B: `Op::Seq`                                                  |
| `crates/lang/src/parser/chain.rs`               | A         | errors carry relative spans instead of `()`                                   |
| `crates/lang/src/parser/segment.rs`             | B         | `VarDefault`, `\$` escape                                                     |
| `crates/core/src/executor.rs`                   | A, C      | structured errors, pipefail, optional terminal, observer/cancel/policy fields |
| `crates/core/src/command.rs`                    | A, C, B   | `Cardinality`, `ExecContext`, ports; B: fallible `resolve`                    |
| `crates/core/src/env.rs`                        | C, B      | dotenvx cache + disable flag; B: root-cause `VarDefault`, strict mode         |
| `crates/lib/src/registry.rs`                    | A, C      | validation, `register` fallible, redirect resolution, host config             |
| `crates/lib/src/config.rs`                      | C         | new module: `HostConfig`, externals                                           |
| `crates/lib/src/builtins/*.rs`                  | A, C      | structured errors; C: exec cwd/timeout, find hardening, policy checks         |
| `crates/slash/src/main.rs`                      | A, C, B   | `--diagnostics=json`; `--file`/`--run`/`--config`                             |
| `crates/lib/src/lib.rs`                         | A, C      | re-export new core items                                                      |
| `docs/specs/000-slash-command-language/spec.md` | A, B      | FR amendments (semantics, FR-001 split rule)                                  |

### Dependencies (public-API consumers that must move with each break)

| File                                                  | Relationship                                |
| ----------------------------------------------------- | ------------------------------------------- |
| `crates/lang/tests/{parser_errors,chain,optional}.rs` | construct `ParseError` with `position`      |
| `crates/testing/tests/proptest_parser.rs`             | matches `Segment` exhaustively (B)          |
| `crates/lib/tests/executor_semantics.rs`              | `CapturingRunner`, `CommandOutput` literals |
| `crates/lib/examples/{custom_command,output_sink}.rs` | `SlashCommand` impls, `register` call       |
| `crates/core/src/executor.rs` (inline tests)          | `EchoRunner`, `SpySink`                     |
| `crates/slash/tests/cli.rs`                           | `--ast-json` shape (span field is additive) |

### Test coverage

Existing: `crates/lang/tests/` (lexer/parser/errors/chain/optional/priority),
`executor_semantics.rs` (gating/pipe/optional), registry inline tests, CLI tests.
Gaps this design fills: trailing-operator and empty-name rejection, limits,
error spans, pipefail matrix, redirect-var resolution, takes_value/cardinality
validation, observer/cancellation, sandbox denial, config externals, `;`/comments/
defaults. Flagged as new tests per milestone in writing-plans; none silently omitted.

### Reference patterns

- Test doubles behind ports: `SpySink` (`executor.rs`), `CapturingRunner`
  (`executor_semantics.rs`) — extend, don't replace.
- Per-builtin typed methods: `EchoMethod`/`ExecMethod` `TryFrom<&Arg>` enums.
- CLI end-to-end tests spawn the real binary (`crates/slash/tests/cli.rs`).

### Risk

- [ ] Public API breaks in every milestone — enumerated under Risk below.
- [ ] Serde: `Command.span` uses `#[serde(default)]`; `Op::Seq`/`Segment::VarDefault`
      are additive variants (new output unreadable by old versions, old output readable).
- [ ] CLI `--ast-json` gains a `span` field per command — additive, existing tests pass.
- [ ] No new external dependencies (`serde`/`thiserror` added to `slash-lib` are
      already workspace dependencies).

## Crate Ownership

- **Owner crates**: `slash-lang` (syntax, spans, limits), `slash-core` (ports,
  executor semantics, env), `slash-lib` (registry, builtins, config host).
  No new crate — each type sits in the crate that already owns its neighbors.
- **Affected**: `slash` CLI composes all of the above; `slash-testing` unchanged
  except proptest match arms.

## Public API

### Milestone A — Harden

`slash-lang` (`parser/span.rs`, new):

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Span { pub start: usize, pub end: usize }
impl Span {
    pub const fn new(start: usize, end: usize) -> Self;
    pub const fn len(&self) -> usize;
    pub const fn is_empty(&self) -> bool;
}
pub fn line_col(source: &str, span: Span) -> (usize, usize); // 1-based
```

`slash-lang` (`parser/mod.rs`, `parser/errors.rs`, `parser/lexer.rs`, `parser/ast.rs`):

```rust
pub struct ParseLimits {
    pub max_source_bytes: usize, pub max_tokens: usize,
    pub max_pipelines: usize, pub max_commands_per_pipeline: usize,
    pub max_paren_depth: usize,
}
impl Default for ParseLimits // 65536, 4096, 256, 256, 64

pub fn parse(input: &str) -> Result<Program, ParseError>;
pub fn parse_with_limits(input: &str, limits: &ParseLimits) -> Result<Program, ParseError>;

pub struct SpannedToken { pub token: Token, pub span: Span }
pub fn lex(input: &str) -> Result<Vec<SpannedToken>, ParseError>;

pub enum LimitKind { SourceBytes, Tokens, Pipelines, CommandsPerPipeline, ParenDepth }

pub enum ParseError {
    InvalidBang { token: String, span: Span },
    InvalidDigits { token: String, span: Span },
    MissingOperator { token: String, span: Span },
    InvalidRedirection { token: String, span: Span },
    MalformedChain { token: String, span: Span },
    InvalidSuffix { token: String, span: Span },
    UnclosedVariable { token: String, span: Span },
    EmptyCommandName { token: String, span: Span },
    EmptyProgram { span: Span },
    TrailingOperator { token: String, span: Span },
    LimitExceeded { kind: LimitKind, span: Span },
}
// Command gains: #[serde(default)] pub span: Span (Command::new sets Span 0..0)
```

Chain/segment internals return `ParseError` with spans relative to the bare
token; `parse` offsets them by the token's source span. Display format changes
from `position {n}` to `bytes {start}..{end}`.

`slash-core` (`executor.rs`, `command.rs`):

```rust
#[derive(Debug)]
pub enum ExecutionError {
    UnknownCommand { command: String },
    InvalidMethod { command: String, method: String, valid_methods: Vec<String> },
    CommandFailed { command: String, message: String },
    RedirectFailed { path: String, message: String },
    Cancelled,
    PolicyDenied { command: String, detail: String },
    UnresolvedVariable { key: String },
}
impl std::fmt::Display for ExecutionError;

pub struct CommandOutput {
    pub stdout: Option<Vec<u8>>, pub stderr: Option<Vec<u8>>,
    pub success: bool, pub exit_code: Option<i32>,
}
impl CommandOutput {
    pub fn with_stdout(data: Vec<u8>) -> Self;          // exit_code: None
    pub fn ok() -> Self;                                 // exit_code: Some(0)
    pub fn exited(stdout: Option<Vec<u8>>, stderr: Option<Vec<u8>>, exit_code: i32) -> Self;
}

pub trait MetadataPolicy { fn on_command(&self, cmd: &Command); }
pub struct NoopMetadataPolicy; // impl MetadataPolicy, no-op

pub trait CommandRunner {
    fn run(&self, cmd: &Command, input: Option<&PipeValue>) -> Result<CommandOutput, ExecutionError>;
    fn resolve_redirect(&self, target: &str) -> String { target.to_string() } // default: identity
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cardinality { Once, Repeated }
pub struct MethodDef { pub name: &'static str, pub takes_value: bool, pub cardinality: Cardinality }
impl MethodDef {
    pub const fn flag(name: &'static str) -> Self;       // cardinality: Once
    pub const fn with_value(name: &'static str) -> Self; // cardinality: Once
    pub const fn repeated(self) -> Self;
}
```

`Executor` gains `with_metadata_policy(self, policy: Box<dyn MetadataPolicy>) -> Self`
(default `NoopMetadataPolicy`); called for every command before dispatch.

`slash-lib` (`registry.rs`):

```rust
#[derive(Debug, thiserror::Error)]
pub enum RegistrationError {
    #[error("duplicate command registration: /{name}")]
    DuplicateCommand { name: String },
}
impl CommandRegistry {
    pub fn register(&mut self, cmd: Box<dyn SlashCommand>) -> Result<(), RegistrationError>;
}
```

A-semantics (no signatures above): pipeline success = AND of non-optional
commands (optionals never fail a pipeline; zero non-optionals ⇒ success);
terminal optional chain returns `PipeValue::Context`; registry enforces
`takes_value` and `Cardinality::Once` (violations are `CommandFailed`);
registry overrides `resolve_redirect` via `segment()` + its `ArgResolver`;
registration keys are normalized, collisions are `DuplicateCommand`.
CLI `--diagnostics=json`: parse errors emit
`{"diagnostic":"parse","message":…,"span":{"start":N,"end":N},"token":…}`,
execution errors emit `{"diagnostic":"execution","message":…}` (Display text).

### Milestone C — Host/runtime

`slash-core` (`executor.rs`, `command.rs`):

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum ExecutionEvent {
    CommandStarted { command: String, priority: Priority, urgency: Urgency },
    CommandFinished { command: String, success: bool, exit_code: Option<i32> },
    BranchSkipped { operator: Op },
    RedirectWritten { path: String, append: bool },
    ContextAccumulated { command: String, present: bool },
}
pub trait ExecutionObserver { fn on_event(&self, event: &ExecutionEvent); }
pub struct NoopObserver; // impl ExecutionObserver, no-op

pub trait CancellationToken { fn is_cancelled(&self) -> bool; }
pub struct NeverCancelled; // impl CancellationToken, always false

pub trait CapabilityPolicy: Send + Sync {
    fn check_read(&self, command: &str, path: &Path) -> Result<(), ExecutionError>;
    fn check_write(&self, command: &str, path: &Path) -> Result<(), ExecutionError>;
    fn check_env(&self, key: &str) -> bool;
    fn check_subprocess(&self, command: &str, program: &str) -> Result<(), ExecutionError>;
    fn allow_dotenvx(&self) -> bool;
}
pub struct AllowAllPolicy; // impl CapabilityPolicy: all Ok/true

pub struct ExecContext<'a> {
    pub policy: &'a dyn CapabilityPolicy,
    pub cancellation: &'a dyn CancellationToken,
    pub cwd: PathBuf,
}
// SlashCommand::execute gains `ctx: &ExecContext` as its last parameter.
// CommandRunner::run gains `ctx: &ExecContext` as its last parameter.
```

`Executor` builders: `with_observer`, `with_cancellation_token`,
`with_capability_policy` (defaults: `NoopObserver`, `NeverCancelled`,
`AllowAllPolicy`). Cancellation is checked before each pipeline and command;
trip ⇒ `Err(ExecutionError::Cancelled)`. `Execute::execute` signature unchanged;
the executor builds `ExecContext` from its fields per call.

`slash-core` (`env.rs`): `SlenvLoader::set_dotenvx_enabled(&mut self, enabled: bool)`
(default true); `dotenvx get` results cached per key in a mutex map.
Deviation from brainstorm: no separate `EnvPort` trait — `ArgResolver` already
is the port; the loader gains cache + kill-switch only.

`slash-lib` (`config.rs`, new; `registry.rs`):

```rust
#[derive(Debug, Clone, serde::Deserialize)]
pub struct HostConfig {
    #[serde(default)] pub workflows: std::collections::HashMap<String, String>,
    #[serde(default)] pub commands: Vec<ExternalCommandDef>,
}
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ExternalCommandDef {
    pub name: String,
    pub argv: Vec<String>,
    #[serde(default)] pub methods: Vec<ConfigMethodDef>,
}
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ConfigMethodDef {
    pub name: String,
    #[serde(default)] pub takes_value: bool,
    #[serde(default)] pub repeated: bool,
}
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("config io error at {path}: {message}")] Io { path: PathBuf, message: String },
    #[error("config parse error at {path}: {message}")] Parse { path: PathBuf, message: String },
    #[error("invalid template placeholder {{{placeholder}}} in command /{command}")]
    InvalidTemplate { command: String, placeholder: String },
}
pub fn load_host_config(path: &Path) -> Result<HostConfig, ConfigError>;
pub fn external_command(def: ExternalCommandDef) -> Result<Box<dyn SlashCommand>, ConfigError>;

impl<A: ArgResolver> CommandRegistry<A> {
    pub fn with_host_config(resolver: A, config: &HostConfig)
        -> Result<Self, RegistrationError>;
}
```

External argv templates support `{primary}` and `{method:<name>}` placeholders,
validated at load against `methods`; stdin receives pipe bytes (or context JSON).
Method names are leaked to `'static` at load — documented as host-lifetime config.
Builtins in C: `/exec.…cwd(path)`, `/exec.…timeout(ms)` (soft failure:
`success=false, exit_code=None` on expiry; kill child), policy checks in
`/read`/`/write`/`/find`/`/exec`, executor checks `check_write` before redirect
sink writes, `/find.…depth(n)` + root `.gitignore` subset + binary skip.
`/exec` itself moves behind an opt-in `exec` cargo feature (default off; the
`slash` CLI enables it explicitly as the trusted local host) — see Amendment
2026-12-14.

CLI (`slash`): `--file <path>` reads program source; `--config <path>` loads
`HostConfig`; `--run <name>` executes a workflow; `-` reads stdin.
Precedence: `--run` > `--file` > argv > stdin.

### Milestone B — Cherry-picked syntax

```rust
// slash-lang ast.rs / lexer.rs / segment.rs
pub enum Op { And, Or, Pipe, PipeErr, Seq }            // Seq: ';' pipeline separator
pub enum Token { /* existing */ Seq }                   // ';'
// Segment gains:
VarDefault { key: String, default: Vec<Segment> }       // ${KEY:-default}, single level
// slash-core command.rs: fallible resolution
pub trait ArgResolver {
    fn resolve(&self, segments: &[Segment]) -> Result<String, ExecutionError>;
}
// slash-core env.rs
impl SlenvLoader { pub fn set_strict(&mut self, strict: bool); } // default false
```

B-semantics: `;` never skips and does not thread output (next pipeline starts
with `None` input); trailing `;` is `TrailingOperator`. `#` at token start
(depth 0) comments to end of line. Depth-0 operators break tokens without
surrounding whitespace. `\$` in segments is a literal `$`. `VarDefault`
resolves its default when the key is unset or empty; strict mode turns
unresolved `VarRef` into `Err(UnresolvedVariable)`.
`Arg::value_str()` on `VarDefault` yields the key (pre-resolution best effort).

## Data Flow

A:

1. Source: program string → lexer (spans) → strict parser (limits) → `Program`.
2. Transform: `Executor` (pipefail, metadata policy) → registry resolves args,
   redirect target, validates methods → builtin.
3. Sink: `OutputSink` writes redirect; `PipeValue` returns to host.

C:

1. Source: config file / `--file` / workflow name → `HostConfig` + program text.
2. Transform: executor emits `ExecutionEvent`s, checks cancellation between
   commands, threads `ExecContext` (policy/cwd) into every builtin.
3. Sink: host observer/cancellation/policy ports observe and bound execution.

B:

1. Source: program string with `;`, comments, tight operators.
2. Transform: scanner tokenizes at depth 0 → `Seq` pipelines run unthreaded;
   resolver expands `VarDefault` (strict-aware).
3. Sink: unchanged.

## Hexagonal Boundaries

| Port (trait)                  | Crate::module          | Adapter (impl)                             |
| ----------------------------- | ---------------------- | ------------------------------------------ |
| `MetadataPolicy`              | `slash-core::executor` | `NoopMetadataPolicy` (default), host impls |
| `ExecutionObserver`           | `slash-core::executor` | `NoopObserver` (default), host impls       |
| `CancellationToken`           | `slash-core::executor` | `NeverCancelled` (default), host impls     |
| `CapabilityPolicy`            | `slash-core::command`  | `AllowAllPolicy` (default), host impls     |
| `ArgResolver` (fallible in B) | `slash-core::command`  | `SlenvArgResolver`, `NoopArgResolver`      |
| Host config / externals       | `slash-lib::config`    | `ExternalCommand` generated adapter        |

## Out of Scope

- Async executor, inter-command streaming, binary-safe optional-context capture.
- General quoting/escaping (only `\$`), glob expansion, `$(…)` substitution,
  pipeline grouping, `!cmd` negation, background `&`, `2>` redirect,
  `${VAR-default}` (unset-only) variant.
- `ignore` crate for `/find` (hand-rolled `.gitignore` subset instead).
- New builtins that bypass the ports, and capability-via-`/exec` composition
  (see Amendment 2026-12-14).
- Deprecation/removal of priority/urgency/verbosity AST fields.

## Amendment 2026-12-14 — builtin policy

Observability and host control are the point of the language: every capability
should be a _structured_ builtin (declared `MethodDef`s, policy-checked,
observer-visible) or a host-declared external under `CapabilityPolicy`.
`/exec` — an opaque `sh -c` string whose internal subcommands, redirects, and
writes are invisible to observers and unchecked by policy — is therefore
demoted behind the opt-in `exec` cargo feature (default off; the `slash` CLI
enables it explicitly). "Compose it with /exec" is not an accepted extension
mechanism. Motivating example for structured file commands: the cargo-rail-ci
README-badge step (~55 lines of bash heredoc in YAML) should become a Slash
program (`/read` → edit → `/write`) once an `/edit`-class builtin exists.

## Sequencing

1. **A** — spans + limits + strictness land together (one breaking pass over
   `ParseError`); semantics (pipefail, optional terminal, validation) second.
2. **C** — C1 config host, C2 observer/cancellation, C3 `ExecContext` trait
   break last within the milestone.
3. **B** — `;`+comments, then whitespace-optional operators (needs A spans),
   then var defaults + strict resolver (needs fallible `ArgResolver`).

Each milestone: spec FR amendments (`spec.md`) before or with code, tests as
listed in Context Map gaps, `cargo xtask verify`-equivalent gates per repo CI.

## Risk

- [ ] **Breaking API changes: yes.**
  - A: `ParseError.position` → `span` (7 variants, renamed fields); `lex`
    returns `Vec<SpannedToken>`; `ExecutionError` variants replaced (call sites:
    all builtins, `registry.rs:94,118`, `main.rs:92-99`, tests);
    `CommandOutput.exit_code` field added; `MethodDef.cardinality` field added;
    `CommandRegistry::register` returns `Result`; parse-error Display wording.
  - C: `SlashCommand::execute` and `CommandRunner::run` gain `&ExecContext`
    (call sites: 6 builtins, `custom_command.rs` example, test runners,
    registry dispatch).
  - B: `ArgResolver::resolve` becomes fallible; `Op`/`Token`/`Segment` gain
    variants (exhaustive matches in env, registry, examples, proptest).
  - Versioning: workspace is 0.2.0; ship each milestone as a minor bump per
    repo release flow, breaks documented in `CHANGELOG.md`.
- [ ] **New external dependency: no.** `serde`/`thiserror` join `slash-lib`
      from the existing workspace set. No `ignore` crate.
- [ ] **Feature flag required: no.** `obfsck` feature surface untouched.
