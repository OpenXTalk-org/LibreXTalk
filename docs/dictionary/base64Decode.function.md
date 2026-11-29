---
name: base64Decode
type: function
layer: engine
status: built
synonyms:
rules: BIN-5
compat: LiveCode
platforms: all
---

# base64Decode

base64 text back to binary data.

## Syntax

```syntax
base64Decode(<text>)
```

## Description

Line breaks and spaces are skipped; any other character that is not base64 is an error.

## Examples

```xtalk
put base64Decode("SGVsbG8sIHdvcmxk")
put the number of bytes in base64Decode("AP8H")
```

```output
Hello, world
3
```

## Related

[`base64Encode`](base64Encode.function.md)
