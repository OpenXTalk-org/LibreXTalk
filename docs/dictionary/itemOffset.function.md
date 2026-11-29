---
name: itemOffset
type: function
layer: engine
status: built
synonyms:
rules: TXT-3
compat: LiveCode
platforms: all
---

# itemOffset

The number of the first item that contains a text, ignoring case; 0 if none does.

## Syntax

```syntax
itemOffset(<find>, <text> [, <skip>])
```

## Description

With `skip`, the first `skip` items are passed over, and the number counts from there. A item matches when it contains the text, as LiveCode does by default (as remembered; check against OXT's documentation).

## Examples

```xtalk
put itemOffset("c", "a,b,c,c", 3)
```

```output
1
```

## Related

[`offset`](offset.function.md), [`item`](item.chunk.md)
