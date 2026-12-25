---
name: codepointOffset
type: function
layer: engine
status: built
synonyms:
rules: TXT-5
compat: LiveCode, OpenXTalk
platforms: all
---

# codepointOffset

Where a text first is in another, in codepoints.

## Syntax

```syntax
codepointOffset(<find>, <text> [, <skip>])
```

## Description

0 when it isn't there. With `skip`, that many are passed over, but the place is still counted from the start of the text, unlike `offset`'s. Case is ignored unless the caseSensitive is true.

## Examples

```xtalk
put codepointOffset("b", "abcb")
put codepointOffset("b", "abcb", 2)
```

```output
2
4
```

## Related

[`offset`](offset.function.md), [`codeunitOffset`](codeunitOffset.function.md)
