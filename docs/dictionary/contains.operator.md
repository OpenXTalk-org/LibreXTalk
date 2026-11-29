---
name: contains
type: operator
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# contains

True if the first text contains the second, ignoring case.

## Syntax

```syntax
<text> contains <text>
```

## Examples

```xtalk
put "Hello World" contains "world"
```

```output
true
```

## Related

[`is in`](is-in.operator.md)
