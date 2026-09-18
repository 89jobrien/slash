# Execution Model

`slash_core::executor::Executor` interprets a parsed `Program` directly. It is generic over a
`CommandRunner`, which dispatches commands, and an `OutputSink`, which handles redirection.

```text
source text -> parser -> Program -> Executor -> CommandRunner -> SlashCommand
                                      |
                                      +-------> OutputSink
```

## Core Types

| Type            | Role                                                        |
| --------------- | ----------------------------------------------------------- |
| `PipeValue`     | Bytes or an `ExecutionContext` flowing between commands     |
| `CommandOutput` | Optional stdout/stderr plus a soft success status            |
| `CommandRunner` | Port for dispatching one normalized parsed command           |
| `OutputSink`    | Port for truncate and append writes                          |
| `Execute`       | Port for running a complete program                          |
| `Executor`      | Applies orchestration semantics around injected adapters     |

`CommandOutput::success` is independent from `Result`. `success: false` drives conditional
branching, while `Err(ExecutionError)` aborts the program.

## Pipeline Execution

1. The runner receives the parsed command and current pipe value.
2. `|` retains stdout as the next command's input.
3. `|&` concatenates stdout and stderr as the next command's input.
4. `>` or `>>` sends stdout to the sink and clears pipeline output.
5. The final command's success status becomes the pipeline status.

`FsOutputSink` implements `>` with `std::fs::write` and `>>` with create-and-append options. A
custom sink can redirect to memory or another destination.

## Conditional Execution

The operator is stored on the pipeline to its left. `&&` skips the next pipeline after failure;
`||` skips it after success.

The current executor also carries the preceding pipeline's final `PipeValue` into the next
conditional pipeline when it runs. This is current Slash behavior, not POSIX shell compatibility.

## Registry Dispatch

`CommandRegistry` finds the normalized name, resolves variable segments, rejects unknown builder
methods, and calls `SlashCommand::execute`. Registering a duplicate name replaces the previous
handler.

## Final Output

Execution returns final bytes or `None`. The current executor does not produce a final context
value: a terminal non-optional command receives optional context as JSON bytes, and an
all-optional pipeline returns `None`.

The CLI writes bytes directly. With final-output redaction enabled, it decodes bytes lossily as
UTF-8 and applies standard obfsck redaction.
