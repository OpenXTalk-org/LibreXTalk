---
name: segmentOffset
type: function
layer: engine
status: built
synonyms: 
rules: CHK-26, TXT-3, TXT-4
compat: LiveCode
platforms: all
---

# segmentOffset

The number of the first segment that contains a text; 0 if none does.

## Syntax

```syntax
segmentOffset(<find>, <text> [, <skip>])
```

## Description

It counts as [`wordOffset`](wordOffset.function.md) does: with `skip`, the first `skip` segments are passed over and the number counts from there. With [`the wholeMatches`](wholeMatches.property.md) the segment must be the text, not only contain it, and [`the caseSensitive`](caseSensitive.property.md) decides whether case matters, as observed in OpenXTalk.

## Examples

```xtalk
put segmentOffset("dog", "it's a dog-eat-dog world")
```

```output
3
```

## Related

[`segment`](segment.chunk.md), [`wordOffset`](wordOffset.function.md), [`offset`](offset.function.md)
