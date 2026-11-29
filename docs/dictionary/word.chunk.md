---
name: word
type: chunk
layer: engine
status: built
synonyms: words
rules: CHK-1, CHK-4
compat: HyperCard, LiveCode
platforms: all
---

# word

A word of text: a run of characters between spaces, tabs, or line breaks.

## Syntax

```syntax
word <n> of <text>
word <n> to <m> of <text>
<ordinal> word of <text>
the number of words in <text>
```

## Description

`of`, `in`, and `from` mean the same. Reading past the end is an error (strict). Writing past the end pads items and lines; for words and characters it is an error.

## Examples

```xtalk
put word 2 of "one  two three"
put the number of words in "a b c"
```

```output
two
3
```

## Related

[`put`](put.command.md), [`ordinals`](ordinals.keyword.md)
