# slash-cmd

`slash-cmd` provides the `slash` binary and wires together parsing, environment resolution,
builtin dispatch, execution, and optional final-output redaction.

## Usage

```text
slash [--redact] <command-string>
```

When running from the workspace:

```sh
cargo run -p slash-cmd -- '/echo(hello world)'
cargo run -p slash-cmd -- '/echo(one) | /write(/tmp/slash-output.txt)'
```

Quote the command string in a shell so operators such as `|`, `&&`, and `>` reach Slash rather
than being interpreted by the shell.

| Setting             | Effect                                               |
| ------------------- | ---------------------------------------------------- |
| `--redact`          | Redact the final output at the standard obfsck level |
| `SLASH_REDACT=1`    | Enable final-output redaction without the flag       |
| `SLASH_REDACT=true` | Enable final-output redaction without the flag       |

With no command string, the binary prints usage and exits with status 1. Parse errors, hard runner
errors, and redirection errors are written to stderr and also exit with status 1. Soft command
failures remain values used by `&&` and `||`; a final soft failure does not change the CLI exit
code.

The binary does not currently provide conventional `--help` or `--version` handling. Any argument
other than `--redact` becomes part of the Slash command string.

## Composition

The CLI constructs these concrete adapters for every invocation:

1. `SlenvLoader` rooted at the current directory;
2. `CommandRegistry` with enabled builtins;
3. `Executor` with `FsOutputSink`;
4. direct stdout output, optionally passed through standard obfsck redaction.

If execution returns a context value, the CLI serializes it as JSON. In normal optional-chain
execution, the terminal non-optional command receives context as bytes before the CLI sees it.

`slash-cmd` always depends on `obfsck` for final-output redaction, independently of the optional
`slash-lib` builtin feature.
