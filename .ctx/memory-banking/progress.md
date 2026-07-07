# Progress: slash

## What works

- Lexer: whitespace tokenization, variable refs, builder chains,
  urgency suffixes, optional markers
- Parser: full AST with pipelines, operators (&&, ||, |, |&, >, >>)
- Executor: pipe context accumulation, optional command handling,
  PipeValue (Bytes | Context)
- Builtins: echo, read, write, exec, find, obfsck (feature-gated), each with
  a typed method enum (`TryFrom<&Arg>`) for builder-chain args (SCL-014)
- Env: SlenvLoader with 4-tier resolution
- Plan compiler: `program_to_plan()` producing `ExecutionStep` vectors
- Crux integration: `slash_plan` (replayable `#[crux::agent]`) and `slash_run`
  (executor orchestrator, generic over `CommandRunner`) — 332a9d2
- 17 replay-oriented integration tests for trace step ordering, snapshot, cache
- CLI binary: slash-cmd
- Testing: proptest strategies for AST generation + 17 Crux integration tests
- CI: `taskit`-driven `.github/workflows/ci.yml` with xtask shim
- Docs: mdBook source at `docs/src/`, plans at `docs/plans/`
- Supply chain: `deny.toml` (cargo-deny), `.githooks/` (pre-commit, pre-push)
- Code quality: rustqual 100%

## In progress

- Nothing active as of 2026-07-06

## Not started

- Publishing to crates.io
- Version bumps beyond 0.1.0
- Remaining HANDOFF items from memory-banking handoff: SCL-014/015/016/018/019
  (some may already be done — need triage against current code)
