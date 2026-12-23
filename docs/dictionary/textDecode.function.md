---
name: textDecode
type: function
layer: engine
status: built
synonyms:
rules: BIN-6, UNI-1, UNI-3, UNI-5, UNI-6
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

The encodings are those of [`textEncode`](textEncode.function.md), UTF-32, MacRoman, CP1252, ASCII, and Native among them. Use MacRoman for text from a classic Mac: a HyperCard-era file read with `url "binfile:"`, or bytes from a resource fork. Bytes that aren't valid in the encoding become the replacement character. A byte order mark at the start is kept, as the character U+FEFF, as in OpenXTalk; `open file` and `url "file:"` are what read a mark and leave it out (UNI-2).

## Examples

```xtalk
put textDecode(textEncode("€", "UTF-16BE"), "UTF-16BE")
put textDecode(textEncode("é", "UTF-32BE"), "UTF-32BE")
put textDecode(numToByte(142) & "l" & numToByte(143) & "ve", "MacRoman")
```

```output
€
é
élève
```

## Related

[`textEncode`](textEncode.function.md), [`macToISO`](macToISO.function.md)
