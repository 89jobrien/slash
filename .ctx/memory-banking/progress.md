# Progress: slash

## What works

- Lexer: whitespace tokenization, variable refs, builder chains,
  urgency suffixes, optional markers
- Parser: full AST with pipelines, operators (&&, ||, |, |&, >, >>)
- Executor: pipe context accumulation, optional command handling,
  PipeValue (Bytes | Context)
- Builtins: echo, read, write, exec, find, obfsck (feature-gated)
- Env: SlenvLoader with 4-tier resolution
- Plan compiler: program_to_plan() producing ExecutionStep vectors
- CLI binary: slash-cmd
- Testing: proptest strategies for AST generation
- Code quality: rustqual 96.5%

## In progress

- Nothing active as of 2026-06-02

## Not started

- CI/CD workflows (.github/workflows/)
- Publishing to crates.io
- Version bumps beyond 0.1.0
- Integration tests with crux-core consumer
