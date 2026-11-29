---
name: textDecode
type: function
layer: engine
status: built
synonyms:
rules: BIN-6
compat: LiveCode
platforms: all
---

# textDecode

Binary data in an encoding back to text.

## Syntax

```syntax
textDecode(<data> [, <encoding>])
```

## Description

Bytes that aren't valid in the encoding become the replacement character.

## Examples

```xtalk
put textDecode(textEncode("€", "UTF-16BE"), "UTF-16BE")
```

```output
€
```

## Related

[`textEncode`](textEncode.function.md)
