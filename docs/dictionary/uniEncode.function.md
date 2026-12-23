---
name: uniEncode
type: function
layer: engine
status: built
synonyms:
rules: UNI-9
compat: LiveCode
platforms: all
---

# uniEncode

Single-byte text as UTF-16 bytes: OpenXTalk's old way, kept for old scripts.

## Syntax

```syntax
uniEncode(<text> [, <language>])
the uniEncode of <text>
```

## Description

OpenXTalk deprecated it in 7.0 in favor of [`textEncode`](textEncode.function.md) and [`textDecode`](textDecode.function.md); it is here so stacks that use it run unchanged. With no language, each byte gains a zero byte after it, little-endian, as on the Intel and ARM machines OpenXTalk runs on. With a language, the bytes are read in that language's set and written as UTF-16. The language may be `English` or `ANSI` (CP1252), `Roman` (MacRoman), `UTF8`, or `Unicode` (also `w`), whose side is UTF-16 already, so the bytes are kept. OpenXTalk's other languages (Japanese, Chinese, Korean, Russian, Greek, and the rest) are an error here: their character sets aren't built. The result is binary data as characters 0 to 255, so `textDecode(x, "UTF-16")` reads it.

## Examples

```xtalk
put the length of uniEncode("AB")
put textDecode(uniEncode("é", "UTF8"), "UTF-16")
```

```output
4
é
```

## Related

[`uniEncode`](uniEncode.function.md), [`uniDecode`](uniDecode.function.md), [`textEncode`](textEncode.function.md), [`textDecode`](textDecode.function.md)
