# Priority and Suffixes

Slash derives scheduling metadata from the raw command token before normalizing its name.

## Priority

| Shape                       | Example        | Priority |
| --------------------------- | -------------- | -------- |
| All uppercase               | `/BUILD`       | Max      |
| Initial uppercase           | `/Build`       | High     |
| Lowercase then uppercase    | `/buildTarget` | Medium   |
| Dash-separated or lowercase | `/run-tests`   | Low      |
| Underscore-separated        | `/run_slow`    | Lowest   |

All-uppercase detection wins over separators. Otherwise underscore detection precedes dash
detection, followed by case analysis.

## Optional Commands

A single `?` marks a command optional. A trailing `??` is invalid.

```text
/inspect?
```

See [Optional Command Context](../execution/optional-context.md) for runtime behavior.

## Verbosity

```text
/build++    # verbosity = 2
/check---   # verbosity = -3
```

The parser stores repeated `+` or `-` markers in an `i8`, saturating at the numeric limit.
Verbosity is metadata; the executor and bundled commands do not interpret it directly.

## Urgency

| Suffix | Urgency |
| ------ | ------- |
| `!`    | Low     |
| `!!`   | Medium  |
| `!!!`  | High    |

Four or more markers, standalone markers, and leading markers are invalid.

## Suffix Order

Optional is innermost, verbosity follows it, and urgency is outermost:

```text
/fetch?++!     # optional, verbosity 2, low urgency
/inspect?--!!! # optional, verbosity -2, high urgency
```

The parser strips them from right to left: urgency, verbosity, then optional.
