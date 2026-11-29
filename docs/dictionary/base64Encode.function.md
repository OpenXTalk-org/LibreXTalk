---
name: base64Encode
type: function
layer: engine
status: built
synonyms:
rules: BIN-3, BIN-5
compat: LiveCode
platforms: all
---

# base64Encode

Bytes as base64 text, with a line break every 76 characters.

## Syntax

```syntax
base64Encode(<data>)
```

## Description

Text is encoded one byte per character when every character is 0 to 255 (so binary data that became text encodes the same), otherwise as UTF-8; use `textEncode` to choose.

## Examples

```xtalk
put base64Encode("Hello, world")
```

```output
SGVsbG8sIHdvcmxk
```

## Related

[`base64Decode`](base64Decode.function.md), [`textEncode`](textEncode.function.md)
