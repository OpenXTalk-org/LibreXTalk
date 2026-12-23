---
name: tokenOffset
type: function
layer: engine
status: built
synonyms: 
rules: CHK-26, TXT-3, TXT-4
compat: LiveCode
platforms: all
---

# tokenOffset

The number of the first token that contains a text; 0 if none does.

## Syntax

```syntax
tokenOffset(<find>, <text> [, <skip>])
```

## Description

It counts as [`wordOffset`](wordOffset.function.md) does: with `skip`, the first `skip` tokens are passed over and the number counts from there. With [`the wholeMatches`](wholeMatches.property.md) the token must be the text, not only contain it, and [`the caseSensitive`](caseSensitive.property.md) decides whether case matters, as observed in OpenXTalk.

## Examples

```xtalk
put tokenOffset("+", "x + 1")
```

```output
2
```

## Related

[`token`](token.chunk.md), [`wordOffset`](wordOffset.function.md), [`offset`](offset.function.md)
