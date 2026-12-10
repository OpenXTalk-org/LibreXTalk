---
name: get
type: command
layer: core syntax, engine
status: built
synonyms:
rules: SET-1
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

`get x` is the same as `put x into it`. Expressions joined with commas are one value, joined with commas, as in `put` and `set`: `get the left of me, the top of me` (SET-1).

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
