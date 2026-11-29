---
name: line
type: chunk
layer: engine
status: built
synonyms: lines
rules: CHK-1, CHK-4
compat: HyperCard, LiveCode
platforms: all
---

# line

A line of text.

## Syntax

```syntax
line <n> of <text>
line <n> to <m> of <text>
<ordinal> line of <text>
the number of lines in <text>
```

## Description

`of`, `in`, and `from` mean the same. Reading past the end is an error (strict). Writing past the end pads items and lines; for words and characters it is an error.

## Examples

```xtalk
put line 2 of ("a" & return & "b")
```

```output
b
```

## Related

[`put`](put.command.md), [`ordinals`](ordinals.keyword.md)
