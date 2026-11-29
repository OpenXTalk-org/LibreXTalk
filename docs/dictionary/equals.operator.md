---
name: =
type: operator
layer: core syntax, engine
status: built
synonyms: is
rules:
compat: HyperCard, LiveCode
platforms: all
---

# =

True if two values are equal: as numbers if both are numbers, otherwise as text ignoring case.

## Syntax

```syntax
<value> = <value>
```

## Examples

```xtalk
put 2 = 2.0
put "Abc" is "aBC"
```

```output
true
true
```
