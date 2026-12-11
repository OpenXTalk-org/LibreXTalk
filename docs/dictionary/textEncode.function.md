---
name: textEncode
type: function
layer: engine
status: built
synonyms:
rules: BIN-6, UNI-1
compat: LiveCode
platforms: all
---

# textEncode

Text as binary data in an encoding: UTF-8 (the default), UTF-16 (little-endian; also UTF-16LE, UTF-16BE), UTF-32 (little-endian, as OpenXTalk writes it on a Mac; also UTF-32LE, UTF-32BE), or ISO-8859-1.

## Syntax

```syntax
textEncode(<text> [, <encoding>])
```

## Description

A character ISO-8859-1 can't hold is an error.

## Examples

```xtalk
put the number of bytes in textEncode("é", "UTF-8")
put the number of bytes in textEncode("é", "ISO-8859-1")
put the number of bytes in textEncode("hi", "UTF-32")
```

```output
2
1
8
```

## Related

[`textDecode`](textDecode.function.md), [`base64Encode`](base64Encode.function.md)
