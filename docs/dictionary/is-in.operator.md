---
name: is in
type: operator
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# is in

True if the first text is inside the second; `is not in` for the opposite.

## Syntax

```syntax
<text> is in <text>
<text> is not in <text>
```

## Examples

```xtalk
put "lo" is in "hello"
put "z" is not in "hello"
```

```output
true
true
```

## Related

[`contains`](contains.operator.md)
