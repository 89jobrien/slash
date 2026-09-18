# Variables

Slash recognizes `$KEY` and `${KEY}` references while lexing command arguments. It stores each
argument as literal and variable-reference segments, then resolves those segments when
`CommandRegistry` dispatches the command.

```text
/echo($GREETING, ${TARGET}!)
/write($OUTPUT_DIR/report.txt)
```

An unbraced name starts with an ASCII letter or underscore and continues with ASCII letters,
digits, or underscores. `${...}` keeps everything between the braces as the key. An unclosed `${`
reference is a parse error.

## Resolution Order

`SlenvLoader` checks:

1. `.slenv` in the configured directory;
2. `.env` in the configured directory;
3. `dotenvx get KEY`, when `dotenvx` is available;
4. the process environment.

`.slenv` overrides `.env`. Files and `dotenvx` availability are loaded lazily on first use.

For direct string resolution, an unknown key preserves its original spelling. For parsed command
segments, an unknown key reaches the command as `$KEY`, including references originally written
as `${KEY}`. The loader warns on stderr when a resolved value resembles a credential.

## Scope

The registry resolves primary arguments and builder-method values. Redirection targets are not
passed through `ArgResolver`.

`NoopArgResolver` concatenates segments without lookup. Its current implementation contributes
only key text for a variable segment, without the `$` marker.

```rust,ignore
use slash_lib::command::NoopArgResolver;
use slash_lib::registry::CommandRegistry;

let registry = CommandRegistry::with_resolver(NoopArgResolver);
```
