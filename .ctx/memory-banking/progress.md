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
- Plan compiler: program_to_plan() producing ExecutionStep vectors
- CLI binary: slash-cmd
- Testing: proptest strategies for AST generation
- CI: `taskit`-driven `.github/workflows/ci.yml`
- Code quality: rustqual 100%

## In progress

- Nothing active as of 2026-07-02

## Not started

- Publishing to crates.io
- Version bumps beyond 0.1.0
- Integration tests against a real crux-core `ExecutionPlan` consumer
