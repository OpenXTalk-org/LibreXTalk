---
name: item
type: chunk
layer: engine
status: built
synonyms: items
rules: CHK-1, CHK-4
compat: HyperCard, LiveCode
platforms: all
---

# item

An item of text: the pieces between itemDelimiters (comma by default).

## Syntax

```syntax
item <n> of <text>
item <n> to <m> of <text>
<ordinal> item of <text>
the number of items in <text>
```

## Description

`of`, `in`, and `from` mean the same. Reading past the end is an error (strict). Writing past the end pads items and lines; for words and characters it is an error.

## Examples

```xtalk
put item 2 of "a,b,c"
put "x" into t
put "z" into item 3 of t
put t
```

```output
b
x,,z
```

## Related

[`put`](put.command.md), [`ordinals`](ordinals.keyword.md)
