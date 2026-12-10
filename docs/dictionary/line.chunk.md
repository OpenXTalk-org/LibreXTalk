---
name: line
type: chunk
layer: engine
status: built
synonyms: lines, row, rows
rules: CHK-1, CHK-4, CHK-15, CHK-16, TBL-6
compat: HyperCard, LiveCode, MediaTalk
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

`row` is MediaTalk's word for a line of a table: `row 2 of x` is `line 2 of x` (TBL-6); see [`column`](column.chunk.md).

`of`, `in`, and `from` mean the same. Reading a chunk that doesn't exist gives empty, as in HyperCard, LiveCode, and OpenXTalk; it is not an error, and `the result` is not changed (CHK-15). A host may show a warning for it (WRN-1): `xt run --warnings`, `:warnings` at the prompt, or the browser's console. A range that runs past the end reads what is there. Writing past the end pads items and lines with delimiters; for words and characters the text goes at the end (CHK-16). Deleting a chunk that doesn't exist does nothing.

## Examples

```xtalk
put line 2 of ("a" & return & "b")
```

```output
b
```

## Related

[`put`](put.command.md), [`ordinals`](ordinals.keyword.md)
