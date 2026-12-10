---
name: item
type: chunk
layer: engine
status: built
synonyms: items
rules: CHK-1, CHK-4, CHK-15, CHK-16, CHK-18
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

`of`, `in`, and `from` mean the same. Reading a chunk that doesn't exist gives empty, as in HyperCard, LiveCode, and OpenXTalk; it is not an error, and `the result` is not changed (CHK-15). A host may show a warning for it (WRN-1): `xt run --warnings`, `:warnings` at the prompt, or the browser's console. A range that runs past the end reads what is there. Writing past the end pads items and lines with delimiters; for words and characters the text goes at the end (CHK-16). Deleting a chunk that doesn't exist does nothing. One delimiter at the very end ends the last piece rather than starting an empty one, as in HyperCard and OpenXTalk (CHK-18): `"a,b,"` has two items, `"a" & return` one line, `","` one empty item, and `"a,b,,"` three; putting into the next piece uses that delimiter, so `put "d" into item 4 of "a,b,"` gives `a,b,,d`.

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
