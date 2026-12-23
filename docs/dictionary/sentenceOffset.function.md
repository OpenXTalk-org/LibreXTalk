---
name: sentenceOffset
type: function
layer: engine
status: built
synonyms: 
rules: CHK-26, TXT-3, TXT-4
compat: LiveCode
platforms: all
---

# sentenceOffset

The number of the first sentence that contains a text; 0 if none does.

## Syntax

```syntax
sentenceOffset(<find>, <text> [, <skip>])
```

## Description

It counts as [`wordOffset`](wordOffset.function.md) does: with `skip`, the first `skip` sentences are passed over and the number counts from there. With [`the wholeMatches`](wholeMatches.property.md) the sentence must be the text, not only contain it, and [`the caseSensitive`](caseSensitive.property.md) decides whether case matters, as observed in OpenXTalk. A sentence keeps the spaces after it, so with the wholeMatches the text must have them too.

## Examples

```xtalk
put sentenceOffset("two", "One. Two. Three.")
```

```output
2
```

## Related

[`sentence`](sentence.chunk.md), [`wordOffset`](wordOffset.function.md), [`offset`](offset.function.md)
