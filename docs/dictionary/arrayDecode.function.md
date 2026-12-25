---
name: arrayDecode
type: function
layer: engine
status: built
synonyms:
rules: ARR-23
compat: LiveCode, OpenXTalk
platforms: all
---

# arrayDecode

The array that `arrayEncode` made some data from.

## Syntax

```syntax
arrayDecode(<data>)
```

## Description

It reads what [`arrayEncode`](arrayEncode.function.md) writes, here and in OpenXTalk. Data that isn't an encoded array, or is damaged, is an error, and so is one nested more than 100 deep.

## Examples

```xtalk
put arrayEncode({"list": ["a", "b"]}) into tData
put arrayDecode(tData) into tArray
put tArray["list"][2]
try
  put arrayDecode("hello") into tArray
catch tError
  put tError
end try
```

```output
b
arrayDecode: this isn't an array made by arrayEncode, or it is damaged
```

## Related

[`arrayEncode`](arrayEncode.function.md), [`JSONToArray`](JSONToArray.function.md)
