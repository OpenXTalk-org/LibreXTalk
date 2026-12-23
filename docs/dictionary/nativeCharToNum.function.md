---
name: nativeCharToNum
type: function
layer: engine
status: built
synonyms:
rules: UNI-8
compat: LiveCode
platforms: all
---

# nativeCharToNum

A character's byte, 0 to 255, in the platform's native character set.

## Syntax

```syntax
nativeCharToNum(<character>)
the nativeCharToNum of <character>
```

## Description

The native set is that of [`numToNativeChar`](numToNativeChar.function.md): MacRoman on macOS and iOS, CP1252 on Windows, ISO-8859-1 elsewhere. A character the set lacks gives 63, the number of `?`, as OpenXTalk's dictionary says. Only the first character counts; empty text is an error.

## Examples

```xtalk
put nativeCharToNum("A")
put nativeCharToNum("✓")
```

```output
65
63
```

## Related

[`numToNativeChar`](numToNativeChar.function.md), [`charToNum`](charToNum.function.md)
