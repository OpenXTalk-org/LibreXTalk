---
name: line
type: chunk
layer: engine
status: built
synonyms: lines, row, rows
rules: CHK-1, CHK-4, CHK-15, CHK-16, CHK-18, TBL-6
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

`of`, `in`, and `from` mean the same. Reading a chunk that doesn't exist gives empty, as in HyperCard, LiveCode, and OpenXTalk; it is not an error, and `the result` is not changed (CHK-15). A host may show a warning for it (WRN-1): `xt run --warnings`, `:warnings` at the prompt, or the browser's console. A range that runs past the end reads what is there. Writing past the end pads items and lines with delimiters; for words and characters the text goes at the end (CHK-16). Deleting a chunk that doesn't exist does nothing. One delimiter at the very end ends the last piece rather than starting an empty one, as in HyperCard and OpenXTalk (CHK-18): `"a,b,"` has two items, `"a" & return` one line, `","` one empty item, and `"a,b,,"` three; putting into the next piece uses that delimiter, so `put "d" into item 4 of "a,b,"` gives `a,b,,d`.

## Examples

```xtalk
put line 2 of ("a" & return & "b")
```

```output
b
```

## Related

[`put`](put.command.md), [`ordinals`](ordinals.keyword.md)
