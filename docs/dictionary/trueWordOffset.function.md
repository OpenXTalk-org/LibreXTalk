---
name: trueWordOffset
type: function
layer: engine
status: built
synonyms: 
rules: CHK-26, TXT-3, TXT-4
compat: LiveCode
platforms: all
---

# trueWordOffset

The number of the first trueWord that contains a text; 0 if none does.

## Syntax

```syntax
trueWordOffset(<find>, <text> [, <skip>])
```

## Description

It counts as [`wordOffset`](wordOffset.function.md) does: with `skip`, the first `skip` trueWords are passed over and the number counts from there. With [`the wholeMatches`](wholeMatches.property.md) the trueWord must be the text, not only contain it, and [`the caseSensitive`](caseSensitive.property.md) decides whether case matters, as observed in OpenXTalk.

## Examples

```xtalk
put trueWordOffset("dog", "it's a dog-eat-dog world")
put trueWordOffset("dog", "it's a dog-eat-dog world", 3)
```

```output
3
2
```

## Related

[`trueWord`](trueWord.chunk.md), [`wordOffset`](wordOffset.function.md), [`offset`](offset.function.md)
