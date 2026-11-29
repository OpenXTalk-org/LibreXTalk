---
name: char
type: chunk
layer: engine
status: built
synonyms: character, chars, characters
rules: CHK-1, CHK-4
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

`of`, `in`, and `from` mean the same. Reading past the end is an error (strict). Writing past the end pads items and lines; for words and characters it is an error.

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
