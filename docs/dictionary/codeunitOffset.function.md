---
name: codeunitOffset
type: function
layer: engine
status: built
synonyms:
rules: TXT-5
compat: LiveCode, OpenXTalk
platforms: all
---

# codeunitOffset

Where a text first is in another, in the units of UTF-16.

## Syntax

```syntax
codeunitOffset(<find>, <text> [, <skip>])
```

## Description

Like `codepointOffset`, but a character outside the most common ones, such as an emoji, counts as two.

## Examples

```xtalk
put numToCodepoint(128512) & "b" into tText
put codeunitOffset("b", tText) && codepointOffset("b", tText)
```

```output
3 2
```

## Related

[`codepointOffset`](codepointOffset.function.md), [`byteOffset`](byteOffset.function.md)
