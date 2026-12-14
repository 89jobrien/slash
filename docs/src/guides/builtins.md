# Builtin Commands

Both `CommandRegistry` constructors install the bundled commands. Four are always available
(`/echo`, `/read`, `/write`, `/find`); `/obfsck` is controlled by the default `obfsck` feature,
and `/exec` requires the opt-in `exec` feature (default off — the `slash` CLI enables it
explicitly; see the 2026-12-14 amendment in the harden-then-host design doc).

## `/echo`

```text
/echo(hello world)
/echo.text(hello).text(world)
/read(message.txt) | /echo
```

The primary argument takes precedence over `.text` methods and pipe input. Multiple `.text`
values are joined with spaces. Generated text ends with a newline; pass-through bytes do not.

## `/read`

`/read(path)` reads a file as bytes with `std::fs::read`. It requires a primary path, ignores pipe
input, and has no builder methods.

## `/write`

```text
/echo(content) | /write(output.txt)
/echo(more) | /write(output.txt).append
```

The default replaces the file. `.append` creates it if needed and appends input. `/write` fails
when its primary path or pipe input is absent.

## `/exec`

```text
/exec(cargo test)
/exec(cargo test).verbose
/read(input.txt) | /exec(wc -l)
```

`/exec` runs its primary value through `sh -c`, writes pipe input to child stdin, and captures
stdout and stderr. `.verbose` writes captured stderr to parent stderr after the child exits; it is
not real-time streaming. The exit status becomes the soft success value used by conditionals.

This is the only builtin that spawns a process. Use it only with trusted input. It sits behind
the `exec` feature because an opaque shell string bypasses observer/policy ports; hosts opt in
explicitly rather than receiving it by default.

## `/find`

```text
/find(src/*.rs)
/find(src/**/*.rs).content(TODO)
```

The matcher supports `*` within a segment, `?` for one character, and a `**` segment for recursive
descent. Results are sorted. `.content(value)` emits `path:line:text` for exact, case-sensitive
matches in UTF-8 files. Matching belongs to `/find`; the language does not expand globs.

## `/obfsck`

```text
/obfsck(inline text)
/read(.env) | /obfsck
/read(log.txt) | /obfsck.level(paranoid)
```

Levels are `minimal`, `standard`, and `paranoid`; `standard` is the default. A primary value takes
precedence over pipe input. The command fails when neither is present.
