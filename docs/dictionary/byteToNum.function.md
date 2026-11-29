---
name: byteToNum
type: function
layer: engine
status: built
synonyms:
rules: BIN-7
compat: LiveCode
platforms: all
---

# byteToNum

The number 0 to 255 of the first byte of a value; empty for empty.

## Syntax

```syntax
byteToNum(<byte>)
```

## Examples

```xtalk
put byteToNum(byte 2 of base64Decode("AP8H"))
```

```output
255
```

## Related

[`numToByte`](numToByte.function.md), [`charToNum`](charToNum.function.md)
