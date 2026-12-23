---
name: wordOffset
type: function
layer: engine
status: built
synonyms:
rules: TXT-3
compat: LiveCode
platforms: all
---

# wordOffset

The number of the first word that contains a text, ignoring case; 0 if none does.

## Syntax

```syntax
wordOffset(<find>, <text> [, <skip>])
```

## Description

With `skip`, the first `skip` words are passed over, and the number counts from there. A word matches when it contains the text, as LiveCode does by default (as remembered; check against OXT's documentation).

## Examples

```xtalk
put wordOffset("ell", "say hello world")
```

```output
2
```

## Related

[`offset`](offset.function.md), [`word`](word.chunk.md), [`trueWordOffset`](trueWordOffset.function.md), [`segmentOffset`](segmentOffset.function.md), [`sentenceOffset`](sentenceOffset.function.md), [`paragraphOffset`](paragraphOffset.function.md), [`tokenOffset`](tokenOffset.function.md)
