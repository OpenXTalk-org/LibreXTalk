---
name: char
type: chunk
layer: engine
status: built
synonyms: character, chars, characters
rules: CHK-1, CHK-4, CHK-15, CHK-16, CHK-20
compat: HyperCard, LiveCode
platforms: all
---

# char

A character of text: one Unicode code point.

## Syntax

```syntax
char <n> of <text>
char <n> to <m> of <text>
<ordinal> char of <text>
the number of chars in <text>
```

## Description

`of`, `in`, and `from` mean the same. Reading a chunk that doesn't exist gives empty, as in HyperCard, LiveCode, and OpenXTalk; it is not an error, and `the result` is not changed (CHK-15). A host may show a warning for it (WRN-1): `xt run --warnings`, `:warnings` at the prompt, or the browser's console. A range that runs past the end reads what is there. Writing past the end pads items and lines with delimiters; for words and characters the text goes at the end (CHK-16). Deleting a chunk that doesn't exist does nothing.

As in OpenXTalk, the `of` may be left out before a variable or a string: `char 2 theBits` is `char 2 of theBits` (CHK-20). Before a keyword (`into`, `is`, `then`, ...) it can't be.

## Examples

```xtalk
put char 2 of "hello"
put char 2 to 4 of "hello"
```

```output
e
ell
```

## Related

[`put`](put.command.md), [`ordinals`](ordinals.keyword.md)
