---
name: keys
type: function
layer: engine
status: built
synonyms:
rules: ARR-4
compat: LiveCode
platforms: all
---

# keys

The keys of an array, one per line, in natural order.

## Syntax

```syntax
the keys of <array>
```

## Description

Whole-number keys come first, by value; then the rest alphabetically without regard to case.

## Examples

```xtalk
put {"b": 1, "a": 2, "10": 3, "2": 4} into t
put the keys of t
```

```output
2
10
a
b
```

## Related

[`array`](array.keyword.md)
