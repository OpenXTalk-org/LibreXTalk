---
name: textEncode
type: function
layer: engine
status: built
synonyms:
rules: BIN-6, UNI-1, UNI-3 to UNI-6
compat: LiveCode
platforms: all
---

# textEncode

Text as binary data in an encoding: UTF-8 (the default), UTF-16 (little-endian; also UTF-16LE, UTF-16BE), UTF-32 (little-endian, as OpenXTalk writes it on a Mac; also UTF-32LE, UTF-32BE), MacRoman, CP1252 (Windows Latin 1), ISO-8859-1, ASCII, or Native.

## Syntax

```syntax
textEncode(<text> [, <encoding>])
```

## Description

Names are matched without regard to case, spaces, or dashes (`utf8`, `macroman`).

- `MacRoman` is the classic Mac OS set HyperCard stacks and old Mac files use. € is 219 (0xDB), as on Mac OS 8.5 and later and in OpenXTalk, and Apple's logo is 240 (U+F8FF). `macintosh`, `Mac`, and `x-mac-roman` are errors, as they are in OpenXTalk (UNI-3).
- `CP1252` is Windows' set; its five unassigned bytes read as the control characters of the same number, so every byte comes back the same.
- `Native` is the platform's own set (UNI-5): MacRoman on macOS and iOS, as in OpenXTalk on a Mac; CP1252 on Windows; ISO-8859-1 elsewhere, the web page included.
- `ASCII` writes `?` for every character past 127 and reads as `Native` does, as OpenXTalk does (UNI-6).
- In MacRoman, CP1252, Native, and ASCII, a character the set lacks becomes `?` (UNI-4), as OpenXTalk writes it. In ISO-8859-1 it is an error. (OpenXTalk itself refuses `ISO-8859-1`, `Latin1`, and `CP1252` on a Mac, though its dictionary lists CP1252.)

## Examples

```xtalk
put the number of bytes in textEncode("é", "UTF-8")
put the number of bytes in textEncode("é", "ISO-8859-1")
put the number of bytes in textEncode("hi", "UTF-32")
put byteToNum(textEncode("é", "MacRoman"))
put textEncode("€✓", "MacRoman") is (numToByte(219) & "?")
```

```output
2
1
8
142
true
```

## Related

[`textDecode`](textDecode.function.md), [`isoToMac`](isoToMac.function.md), [`nativeCharToNum`](nativeCharToNum.function.md), [`uniEncode`](uniEncode.function.md), [`base64Encode`](base64Encode.function.md)
