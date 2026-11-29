---
name: byte
type: chunk
layer: engine
status: built
synonyms: bytes
rules: BIN-4
compat: LiveCode
platforms: all
---

# byte

A byte of binary data, or of text.

## Syntax

```syntax
byte <n> of <value>
byte <n> to <m> of <value>
<ordinal> byte of <value>
the number of bytes in <value>
```

## Description

In binary data, and in any text whose characters are all 0 to 255, a byte is the same as a character, so bytes can be read, written, deleted, and walked with `repeat for each byte`. In text with wider characters, bytes are its UTF-8 bytes: they can be read and counted, and changing one is an error (use `char`).

## Examples

```xtalk
put base64Decode("AP8H") into tData
put the number of bytes in tData
put byteToNum(last byte of tData)
put the number of bytes in "€"
```

```output
3
7
3
```

## Related

[`char`](char.chunk.md), [`byteToNum`](byteToNum.function.md)
