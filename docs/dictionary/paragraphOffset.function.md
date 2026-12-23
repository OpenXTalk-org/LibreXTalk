---
name: paragraphOffset
type: function
layer: engine
status: built
synonyms: 
rules: CHK-26, TXT-3, TXT-4
compat: LiveCode
platforms: all
---

# paragraphOffset

The number of the first paragraph that contains a text; 0 if none does.

## Syntax

```syntax
paragraphOffset(<find>, <text> [, <skip>])
```

## Description

It counts as [`wordOffset`](wordOffset.function.md) does: with `skip`, the first `skip` paragraphs are passed over and the number counts from there. With [`the wholeMatches`](wholeMatches.property.md) the paragraph must be the text, not only contain it, and [`the caseSensitive`](caseSensitive.property.md) decides whether case matters, as observed in OpenXTalk.

## Examples

```xtalk
put paragraphOffset("b", "a" & return & "b")
```

```output
2
```

## Related

[`paragraph`](paragraph.chunk.md), [`wordOffset`](wordOffset.function.md), [`offset`](offset.function.md)
