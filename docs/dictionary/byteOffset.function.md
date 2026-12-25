---
name: byteOffset
type: function
layer: engine
status: built
synonyms:
rules: TXT-5
compat: LiveCode, OpenXTalk
platforms: all
---

# byteOffset

Where some bytes first are in data.

## Syntax

```syntax
byteOffset(<find>, <data> [, <skip>])
```

## Description

0 when they aren't there. With `skip`, that many bytes are passed over, and the place is counted from there, as `offset` does. Bytes are compared exactly, whatever the caseSensitive.

## Examples

```xtalk
put byteOffset("c", "abc")
put byteOffset("B", "abc")
```

```output
3
0
```

## Related

[`offset`](offset.function.md), [`codepointOffset`](codepointOffset.function.md), [`byte`](byte.chunk.md)
