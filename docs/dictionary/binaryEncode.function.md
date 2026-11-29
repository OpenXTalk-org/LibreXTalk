---
name: binaryEncode
type: function
layer: engine
status: built
synonyms:
rules: BIN-10
compat: LiveCode
platforms: all
---

# binaryEncode

Builds binary data from values, by a list of formats.

## Syntax

```syntax
binaryEncode(<formats>, <value> [, <value> ...])
```

## Description

| letter | meaning |
|---|---|
| `a`, `A` | text, padded with nulls (`a`) or spaces (`A`); decoding `A` drops trailing spaces and nulls |
| `b`, `B` | bits as `0` and `1`, low bit (`b`) or high bit (`B`) first in each byte |
| `h`, `H` | hex digits, low (`h`) or high (`H`) nibble first in each byte |
| `c`, `C` | 1-byte integer, signed or unsigned |
| `s`, `S` | 2-byte integer, signed or unsigned, the machine's byte order |
| `i`, `I` | 4-byte integer, signed or unsigned, the machine's byte order |
| `n`, `m` | 2-byte integer, signed or unsigned, big-endian |
| `N`, `M` | 4-byte integer, signed or unsigned, big-endian |
| `f`, `d` | 4- or 8-byte floating point, the machine's byte order |
| `x` | a null byte when encoding; a skipped byte when decoding |

Each letter may be followed by an amount: a whole number, or `*` for all the rest.

For text, bits, and hex the amount counts characters, bits, or digits of one value; for numbers it counts values. A value is still given for `x`, and ignored. A number too big for its field keeps its low bits; text where a number is needed, or too few values, is an error. As LiveCode documents it; the cases its documentation leaves open are Provisional.

## Examples

```xtalk
put binaryEncode("A4Mn", "RIFF", 1024, -2) into tData
put the number of bytes in tData
put byteToNum(binaryEncode("B*", "01111111"))
```

```output
10
127
```

## Related

[`binaryDecode`](binaryDecode.function.md), [`numToByte`](numToByte.function.md)
