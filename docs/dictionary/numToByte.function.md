---
name: numToByte
type: function
layer: engine
status: built
synonyms:
rules: BIN-7
compat: LiveCode
platforms: all
---

# numToByte

A one-byte binary value from a number 0 to 255 (only the low 8 bits count).

## Syntax

```syntax
numToByte(<number>)
```

## Examples

```xtalk
put byteToNum(numToByte(200))
```

```output
200
```

## Related

[`byteToNum`](byteToNum.function.md), [`numToChar`](numToChar.function.md)
