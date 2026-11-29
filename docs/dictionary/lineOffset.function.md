---
name: lineOffset
type: function
layer: engine
status: built
synonyms:
rules: TXT-3
compat: LiveCode
platforms: all
---

# lineOffset

The number of the first line that contains a text, ignoring case; 0 if none does.

## Syntax

```syntax
lineOffset(<find>, <text> [, <skip>])
```

## Description

With `skip`, the first `skip` lines are passed over, and the number counts from there. A line matches when it contains the text, as LiveCode does by default (as remembered; check against OXT's documentation).

## Examples

```xtalk
put lineOffset("B", "a" & return & "b")
```

```output
2
```

## Related

[`offset`](offset.function.md), [`line`](line.chunk.md)
