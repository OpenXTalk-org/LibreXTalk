---
name: is an array
type: operator
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# is an array

True if a value is an array; `is not an array` for the opposite.

## Syntax

```syntax
<value> is an array
<value> is not an array
```

## Description

`is a array` is accepted.

## Examples

```xtalk
put [1, 2] is an array
put "text" is an array
```

```output
true
false
```

## Related

[`array`](array.keyword.md)
