---
name: binaryDecode
type: function
layer: core syntax, engine
status: built
synonyms:
rules: BIN-11
compat: LiveCode
platforms: all
---

# binaryDecode

Reads values out of binary data into variables, by a list of formats, and gives how many it filled.

## Syntax

```syntax
binaryDecode(<formats>, <data>, <variable> [, <variable> ...])
```

## Description

The formats are those of `binaryEncode`:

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

Text (`a`, `A`), bits (`b`, `B`), and hex digits (`h`, `H`) fill one variable per entry. Each number fills its own variable, so `n2` needs two. `x` skips bytes; its variable is given and left alone, and not counted. When the data runs out, decoding stops: the result says how many variables were filled. The arguments after the data must be variable names. LiveCode's documentation disagrees with itself on whether `i5` fills one variable or five; one per value is used here (Provisional).

## Examples

```xtalk
put binaryEncode("a4MnC", "WAVE", 70000, -5, 200) into tData
put binaryDecode("a4MnC", tData, tKind, tSize, tShift, tByte)
put tKind && tSize && tShift && tByte
```

```output
4
WAVE 70000 -5 200
```

## Related

[`binaryEncode`](binaryEncode.function.md), [`byte`](byte.chunk.md)
