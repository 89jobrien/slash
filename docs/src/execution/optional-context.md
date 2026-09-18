# Optional Command Context

The `?` suffix changes a piped command from byte-stream composition to context accumulation.

```text
/discover? | /inspect? | /report
```

For each optional command, the executor:

1. runs it without input;
2. decodes stdout as UTF-8;
3. stores valid text under the normalized command name;
4. stores null when stdout is absent or invalid UTF-8.

The first non-optional command closes the chain and receives the context serialized as JSON bytes.
Conceptually, its input resembles:

```json
{
  "discover": "discovery output",
  "inspect": "inspection output"
}
```

The context type is `slashcrux::ExecutionContext`, re-exported as
`slash_core::executor::Context`. Slash retains `slashcrux` for this type only.

## Edge Cases

- Repeating an optional command name updates the same key.
- The last optional command's success becomes the pipeline status.
- An all-optional pipeline returns no output; its context is not emitted.
- Optional commands ignore ordinary pipe input and run independently.
- A hard runner error still aborts execution; optional does not suppress errors.
