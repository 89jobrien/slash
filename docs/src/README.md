# Slash

Slash is a compact command orchestration language for AI agents and configuration-driven tools.
It parses slash-prefixed commands into a Rust AST and executes that AST through pluggable command,
argument-resolution, and output ports.

```text
/read(config.toml) | /obfsck.level(paranoid) > safe-config.txt
/check? | /inspect? | /report
/build && /test || /echo(build failed)
```

Slash is intentionally smaller than a shell. It has no quoting, escaping, command substitution, or
language-level glob expansion. Instead, it provides structured command arguments, pipelines,
conditionals, redirection, variable references, and metadata inferred from command spelling.

## What the Workspace Provides

- `slash-lang` tokenizes and parses command strings into a serializable `Program` AST.
- `slash-core` executes programs through `CommandRunner`, `ArgResolver`, and `OutputSink` ports.
- `slash-lib` supplies a registry, facade exports, and six bundled commands.
- `slash-cmd` builds the `slash` CLI from those components.
- `slash-testing` supplies shared property-test profiles.

## Start Here

1. [Install and build Slash](./getting-started/installation.md).
2. Run the [first workflow](./getting-started/first-workflow.md).
3. Learn the [command syntax](./language/syntax.md) and
   [operators](./language/operators-and-errors.md).
4. Review the [builtin commands](./guides/builtins.md) or implement a
   [custom command](./guides/custom-commands.md).

## Design Boundaries

The parser produces one execution representation: `slash_lang::parser::ast::Program`. The
executor interprets that AST directly. Slash does not project commands into a separate plan or
provide a tracing runtime. The `slashcrux` dependency remains only for the `ExecutionContext`
used by optional command chains.
