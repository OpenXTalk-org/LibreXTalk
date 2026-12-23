---
name: uniDecode
type: function
layer: engine
status: built
synonyms:
rules: UNI-9
compat: LiveCode
platforms: all
---

# uniDecode

UTF-16 bytes back to single-byte text: OpenXTalk's old way, kept for old scripts.

## Syntax

```syntax
uniDecode(<data> [, <language>])
the uniDecode of <data>
```

## Description

The inverse of [`uniEncode`](uniEncode.function.md), deprecated in OpenXTalk 7.0 like it. With no language, the second byte of each pair is taken out (an odd last byte is left out): `uniDecode("ABCDE")` is `AC`, as OpenXTalk's dictionary describes it for Intel machines; its own example says `BD`, which contradicts that. With a language, the UTF-16 is written in that language's set, `?` for a character it lacks. The language may be `English` or `ANSI` (CP1252), `Roman` (MacRoman), `UTF8`, or `Unicode` (also `w`), whose side is UTF-16 already, so the bytes are kept. OpenXTalk's other languages (Japanese, Chinese, Korean, Russian, Greek, and the rest) are an error here: their character sets aren't built.

## Examples

```xtalk
put uniDecode(uniEncode("AB"))
put uniDecode("ABCDE")
```

```output
AB
AC
```

## Related

[`uniEncode`](uniEncode.function.md), [`uniDecode`](uniDecode.function.md), [`textEncode`](textEncode.function.md), [`textDecode`](textDecode.function.md)
