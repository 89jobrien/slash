# slash

`slash` provides the `slash` binary and wires together parsing, environment resolution,
builtin dispatch, execution, and optional final-output redaction.

## Usage

```text
slash [--redact] [--diagnostics=json] <command-string>
slash --list
slash --ast-json <command-string>
slash --version
slash --help
```

When running from the workspace:

```sh
cargo run -p slash -- '/echo(hello world)'
cargo run -p slash -- '/echo(one) | /write(/tmp/slash-output.txt)'
```

Quote the command string in a shell so operators such as `|`, `&&`, and `>` reach Slash rather
than being interpreted by the shell.

| Setting              | Effect                                                 |
| -------------------- | ------------------------------------------------------ |
| `--redact`           | Redact the final output at the standard obfsck level   |
| `--list`             | List registered commands and accepted methods          |
| `--ast-json`         | Print the parsed AST as JSON without executing it      |
| `--diagnostics=json` | Single-line JSON parse/execution diagnostics on stderr |
| `--version` / `-V`   | Print the version and exit                             |
| `--help` / `-h`      | Print usage to stdout and exit 0                       |
| `SLASH_REDACT=1`     | Enable final-output redaction without the flag         |
| `SLASH_REDACT=true`  | Enable final-output redaction without the flag         |

With no command string, the binary prints usage and exits with status 1. Parse errors, hard runner
errors, and redirection errors are written to stderr and also exit with status 1. Soft command
failures remain values used by `&&` and `||`; a final soft failure does not change the CLI exit
code.

`--help`/`-h` prints usage to stdout and exits 0; `--version`/`-V` prints the version.
`--diagnostics=json` switches parse and execution errors to single-line JSON on stderr (parse
errors include the byte `span` and offending `token`). `--list`
takes precedence over other modes. `--ast-json` still validates syntax, but does not resolve
variables or dispatch commands. AST JSON is not passed through final-output redaction.

## Composition

The CLI constructs these concrete adapters for every invocation:

1. `SlenvLoader` rooted at the current directory;
2. `CommandRegistry` with enabled builtins;
3. `Executor` with `FsOutputSink`;
4. direct stdout output, optionally passed through standard obfsck redaction.

The current executor does not return context values to the CLI. A terminal non-optional command
receives optional context as JSON bytes, while an all-optional pipeline returns no output.

`slash` always depends on `obfsck` for final-output redaction, independently of the optional
`slash-lib` builtin feature.
