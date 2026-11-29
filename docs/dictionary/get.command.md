---
name: get
type: command
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# get

Puts the value of an expression into the variable `it`.

## Syntax

```syntax
get <expression>
```

## Description

`get x` is the same as `put x into it`.

## Examples

```xtalk
get 6 * 7
put it
```

```output
42
```

## Related

[`put`](put.command.md), [`it`](it.keyword.md)
