---
name: arrayEncode
type: function
layer: engine
status: built
synonyms:
rules: ARR-22
compat: LiveCode, OpenXTalk
platforms: all
---

# arrayEncode

An array as binary data, in OpenXTalk's own form.

## Syntax

```syntax
arrayEncode(<array> [, <version>])
```

## Description

The data can go in a file or over a network, and [`arrayDecode`](arrayDecode.function.md) makes the array again, here or in OpenXTalk. Arrays in the array, binary data, and numbers and booleans a calculation made keep their types. Anything but an array gives an empty array's data.

The version is taken and changes nothing: OpenXTalk 9 writes the same for "7.0" and for none. The order of the elements isn't OpenXTalk's, which promises none.

## Examples

```xtalk
put 36 into tPerson["age"]
put "Ada" into tPerson["name"]
put arrayEncode(tPerson) into tData
put arrayDecode(tData) into tCopy
put tCopy["name"] && tCopy["age"]
put byteToNum(byte 1 of tData)
```

```output
Ada 36
6
```

## Related

[`arrayDecode`](arrayDecode.function.md), [`ArrayToJSON`](ArrayToJSON.function.md), [`combine`](combine.command.md)
