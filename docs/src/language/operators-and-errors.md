# Operators and Errors

Slash requires an explicit operator between commands. Pipelines bind more tightly than
conditional operators.

## Operators

| Operator | Meaning                                                   |
| -------- | --------------------------------------------------------- |
| `|`      | Pass stdout bytes to the next command                     |
| `|&`     | Pass stdout followed by stderr to the next command        |
| `&&`     | Run the next pipeline only when the previous one succeeds |
| `||`     | Run the next pipeline only when the previous one fails    |
| `>`      | Write final command stdout, replacing the destination     |
| `>>`     | Append final command stdout to the destination            |

`CommandOutput::success` controls `&&` and `||`. A soft failure does not return an error. A
returned `ExecutionError` is a hard failure and stops execution.

`|&` concatenates stdout and stderr without preserving a boundary. Redirection closes a pipeline,
although another pipeline may follow after `&&` or `||`.

## Precedence

`/check && /lint | /format || /fallback` parses as `/check`, then the `/lint | /format`
pipeline, then `/fallback`.

## Parse Errors

| Error                | Example                               |
| -------------------- | ------------------------------------- |
| `InvalidBang`        | `/build!!!!` or standalone `!`        |
| `InvalidDigits`      | `/build2`                             |
| `MissingOperator`    | `/build /test`                        |
| `InvalidRedirection` | `/build >` or `/build > out | /read` |
| `MalformedChain`     | `/build.target(release`               |
| `InvalidSuffix`      | `/build??`                            |
| `UnclosedVariable`   | `/echo(${NAME)`                       |

Most positions are zero-based token indexes. `UnclosedVariable` identifies the byte offset in the
segmented value.

`ExecutionError::Runner` covers dispatch and command failures. `ExecutionError::Redirect` covers
failures produced by the configured `OutputSink`.
