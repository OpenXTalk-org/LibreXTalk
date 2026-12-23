---
name: numToNativeChar
type: function
layer: engine
status: built
synonyms:
rules: UNI-8
compat: LiveCode
platforms: all
---

# numToNativeChar

The character a byte 0 to 255 stands for in the platform's native character set.

## Syntax

```syntax
numToNativeChar(<number>)
the numToNativeChar of <number>
```

## Description

The native set is MacRoman on macOS and iOS, as in OpenXTalk on a Mac, CP1252 on Windows, and ISO-8859-1 elsewhere, the web page included ([`textEncode`](textEncode.function.md)'s `Native`, UNI-5). So `numToNativeChar(138)` is ä on a Mac and a control character on Linux. A number outside 0 to 255 is an error. For text that may be any Unicode character, use [`numToCodepoint`](numToChar.function.md).

## Examples

```xtalk
put numToNativeChar(65)
```

```output
A
```

## Related

[`nativeCharToNum`](nativeCharToNum.function.md), [`numToChar`](numToChar.function.md), [`textEncode`](textEncode.function.md)
